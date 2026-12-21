use sable_model::text::visible_name;

use matrix_sdk::RoomState;
use matrix_sdk::deserialized_responses::RawAnySyncOrStrippedState;
use matrix_sdk::ruma::api::client::account::request_openid_token;
use matrix_sdk::ruma::api::client::relations::{
    get_relating_events, get_relating_events_with_rel_type,
};
use matrix_sdk::ruma::api::client::user_directory::search_users;
use matrix_sdk::ruma::api::client::voip::get_turn_server_info;
use matrix_sdk::ruma::api::{Direction, error::FromHttpResponseError};
use matrix_sdk::ruma::events::AnyTimelineEvent;
use matrix_sdk::ruma::events::relation::RelationType;
use matrix_sdk::ruma::serde::Raw;
use matrix_sdk::ruma::{OwnedEventId, OwnedRoomId, UInt};
use serde_json::Value;

use crate::protocol::{
    OpenIdTokenView, PaginationDirection, RelationsView, RpcCode, RpcError, TurnServerView,
    UserDirectoryEntryView,
};
use crate::{ResultExt, SignedIn};

pub(crate) struct RelationsFilter<'a> {
    pub rel_type: Option<&'a str>,
    pub event_type: Option<&'a str>,
    pub from: Option<&'a str>,
    pub to: Option<&'a str>,
    pub limit: Option<u32>,
    pub direction: Option<PaginationDirection>,
}

fn with_room_id(mut event: Value, room_id: &ruma::RoomId) -> Value {
    if let Some(object) = event.as_object_mut() {
        object
            .entry("room_id")
            .or_insert_with(|| Value::String(room_id.to_string()));
    }
    event
}

async fn fetch_well_known(client: &matrix_sdk::Client, base: &url::Url) -> Option<Value> {
    let response = client
        .http_client()
        .raw()
        .get(base.join("/.well-known/matrix/client").ok()?)
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    serde_json::from_str(&response.text().await.ok()?).ok()
}

impl SignedIn {
    pub(crate) async fn room_state_events_raw(
        &self,
        room_id: &OwnedRoomId,
        event_type: &str,
        state_key: Option<&str>,
    ) -> Result<Vec<Value>, RpcError> {
        let room = self.room(room_id)?;
        let wanted = |json: &Value| {
            state_key
                .is_none_or(|wanted| json.get("state_key").and_then(Value::as_str) == Some(wanted))
        };
        // Sliding sync only stores the state types in its `required_state`.
        if room.state() == RoomState::Joined && event_type != "m.room.member" {
            match self.room_state_snapshot(room_id).await {
                Ok(snapshot) => {
                    return Ok(snapshot
                        .iter()
                        .filter_map(|raw| serde_json::from_str::<Value>(raw.json().get()).ok())
                        .filter(|json| json.get("type").and_then(Value::as_str) == Some(event_type))
                        .filter(wanted)
                        .map(|json| with_room_id(json, room_id))
                        .collect());
                }
                Err(error) => {
                    tracing::warn!(room = %room_id, %error, "room state read from the store after the state fetch failed");
                }
            }
        }
        let events = self
            .core()
            .with_open_stores(async || room.get_state_events(event_type.into()).await)
            .await
            .or_failed(self.core(), "room_state_events_raw")?;

        Ok(events
            .into_iter()
            .filter_map(|event| {
                let raw = match &event {
                    RawAnySyncOrStrippedState::Sync(raw) => raw.json(),
                    RawAnySyncOrStrippedState::Stripped(raw) => raw.json(),
                };
                serde_json::from_str::<Value>(raw.get()).ok()
            })
            .filter(wanted)
            .map(|json| with_room_id(json, room_id))
            .collect())
    }

    pub(crate) async fn search_user_directory(
        &self,
        term: &str,
        limit: Option<u32>,
    ) -> Result<(bool, Vec<UserDirectoryEntryView>), RpcError> {
        let mut request = search_users::v3::Request::new(term.to_owned());
        if let Some(limit) = limit {
            request.limit = UInt::from(limit);
        }

        let response = self
            .client()
            .send(lenient_user_directory::Request::new(request))
            .await
            .or_failed(self.core(), "search_user_directory")?;

        Ok((response.limited, directory_entries(&response.results)))
    }

    pub(crate) async fn room_event_relations(
        &self,
        room_id: &OwnedRoomId,
        event_id: &OwnedEventId,
        filter: RelationsFilter<'_>,
    ) -> Result<RelationsView, RpcError> {
        const LABEL: &str = "room_event_relations";
        let room = self.room(room_id)?;
        let client = room.client();
        let limit = filter.limit.map(UInt::from);
        let dir = match filter.direction {
            Some(PaginationDirection::Forward) => Direction::Forward,
            _ => Direction::Backward,
        };
        let from = filter.from.map(str::to_owned);
        let to = filter.to.map(str::to_owned);

        let (chunk, next_batch, prev_batch) = if let Some(rel_type) = filter.rel_type {
            let mut request = get_relating_events_with_rel_type::v1::Request::new(
                room_id.clone(),
                event_id.clone(),
                RelationType::from(rel_type),
            );
            request.from = from;
            request.to = to;
            request.limit = limit;
            request.dir = dir;
            let response = client.send(request).await.or_failed(self.core(), LABEL)?;
            (response.chunk, response.next_batch, response.prev_batch)
        } else {
            let mut request =
                get_relating_events::v1::Request::new(room_id.clone(), event_id.clone());
            request.from = from;
            request.to = to;
            request.limit = limit;
            request.dir = dir;
            let response = client.send(request).await.or_failed(self.core(), LABEL)?;
            (response.chunk, response.next_batch, response.prev_batch)
        };

        let mut events = Vec::with_capacity(chunk.len());
        for raw in chunk {
            let raw = raw.cast::<AnyTimelineEvent>();
            let decrypted = if raw.get_field::<String>("type").ok().flatten().as_deref()
                == Some("m.room.encrypted")
            {
                room.decrypt_event(raw.cast_ref_unchecked(), None)
                    .await
                    .ok()
                    .filter(|event| event.encryption_info().is_some())
                    .and_then(|event| serde_json::from_str::<Value>(event.raw().json().get()).ok())
            } else {
                None
            };
            let Some(json) =
                decrypted.or_else(|| serde_json::from_str::<Value>(raw.json().get()).ok())
            else {
                continue;
            };
            if filter
                .event_type
                .is_some_and(|wanted| json.get("type").and_then(Value::as_str) != Some(wanted))
            {
                continue;
            }
            events.push(with_room_id(json, room_id));
        }

        Ok(RelationsView {
            chunk: events,
            next_batch,
            prev_batch,
        })
    }

    pub(crate) async fn turn_server(&self) -> Result<TurnServerView, RpcError> {
        let response = match self
            .client()
            .send(get_turn_server_info::v3::Request::new())
            .await
        {
            Ok(response) => response,
            // A homeserver without TURN answers `{}`, which has no `username`.
            Err(matrix_sdk::HttpError::Api(error))
                if matches!(*error, FromHttpResponseError::Deserialization(_)) =>
            {
                tracing::debug!("the homeserver has no TURN server");
                return Ok(TurnServerView {
                    username: String::new(),
                    password: String::new(),
                    uris: Vec::new(),
                    ttl_ms: 0,
                });
            }
            Err(error) => return Err(self.core().rpc_error("turn_server", &error)),
        };
        Ok(TurnServerView {
            username: response.username,
            password: response.password,
            uris: response.uris,
            ttl_ms: u64::try_from(response.ttl.as_millis()).unwrap_or(u64::MAX),
        })
    }

    /// The account's `/.well-known/matrix/client`, looked up on its server
    /// name first because the homeserver URL it delegates to rarely serves it.
    pub(crate) async fn well_known(&self) -> Result<Option<Value>, RpcError> {
        let client = self.client();
        let named = client
            .user_id()
            .and_then(|user| url::Url::parse(&format!("https://{}", user.server_name())).ok());
        let advertised = url::Url::parse(client.homeserver().as_str()).ok();
        for base in named.into_iter().chain(advertised) {
            if let Some(well_known) = fetch_well_known(client, &base).await {
                return Ok(Some(well_known));
            }
        }
        Ok(None)
    }

    pub(crate) async fn openid_token(&self) -> Result<OpenIdTokenView, RpcError> {
        let client = self.client();
        let user_id = client.user_id().ok_or(RpcCode::NotLoggedIn)?.to_owned();

        let response = client
            .send(request_openid_token::v3::Request::new(user_id))
            .await
            .or_failed(self.core(), "openid_token")?;

        Ok(OpenIdTokenView {
            access_token: response.access_token,
            token_type: response.token_type.to_string(),
            matrix_server_name: response.matrix_server_name.to_string(),
            expires_in_ms: u64::try_from(response.expires_in.as_millis()).unwrap_or(u64::MAX),
        })
    }
}

fn directory_entries(results: &[Raw<search_users::v3::User>]) -> Vec<UserDirectoryEntryView> {
    results
        .iter()
        .filter_map(|raw| crate::lenient::parse_or_skip(raw, "user directory result"))
        .map(|user| {
            let real_name = user.display_name.and_then(visible_name);
            let real_avatar_url = user.avatar_url.map(|url| url.to_string());
            UserDirectoryEntryView {
                user_id: user.user_id.to_string(),
                display_name: real_name.clone(),
                avatar_url: real_avatar_url.clone(),
                real_name,
                real_avatar_url,
            }
        })
        .collect()
}

mod lenient_user_directory {
    use ruma::api::client::user_directory::search_users;
    use ruma::api::response;
    use ruma::serde::Raw;

    pub(crate) type Request = crate::lenient::Request<search_users::v3::Request, Response>;

    #[response]
    pub(crate) struct Response {
        pub results: Vec<Raw<search_users::v3::User>>,
        pub limited: bool,
    }
}

#[cfg(test)]
#[path = "room_events_tests.rs"]
mod tests;
