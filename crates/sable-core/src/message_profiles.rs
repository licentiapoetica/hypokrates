use matrix_sdk::Room;
use matrix_sdk::ruma::TransactionId;
use matrix_sdk::ruma::events::room::message::RoomMessageEventContentWithoutRelation;
use matrix_sdk::ruma::events::{AnyMessageLikeEventContent, MessageLikeEventContent};
use matrix_sdk::ruma::serde::Raw;
use matrix_sdk::send_queue::LocalEchoContent;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::Core;
use crate::ResultExt;
use crate::protocol::{PerMessageProfileView, PronounView, RpcError};

pub(crate) const PER_MESSAGE_PROFILE: &str = "com.beeper.per_message_profile";

#[derive(Serialize)]
struct PronounOut {
    summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
}

impl From<&PronounView> for PronounOut {
    fn from(pronoun: &PronounView) -> Self {
        Self {
            summary: pronoun.summary.clone(),
            language: pronoun.language.clone(),
        }
    }
}

#[derive(Serialize)]
struct ColorsOut {
    #[serde(skip_serializing_if = "Option::is_none")]
    on_light: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    on_dark: Option<String>,
}

impl ColorsOut {
    fn new(on_light: Option<String>, on_dark: Option<String>) -> Option<Self> {
        (on_light.is_some() || on_dark.is_some()).then_some(Self { on_light, on_dark })
    }
}

#[derive(Serialize)]
struct LookOut {
    #[serde(rename = "io.fsky.nyx.pronouns", skip_serializing_if = "Vec::is_empty")]
    pronouns: Vec<PronounOut>,
    #[serde(rename = "eu.she-a.color", skip_serializing_if = "Option::is_none")]
    colors: Option<ColorsOut>,
    #[serde(
        rename = "net.f0rest.biography",
        skip_serializing_if = "Option::is_none"
    )]
    pub biography: Option<String>,
    #[serde(
        rename = "net.f0rest.banner_url",
        skip_serializing_if = "Option::is_none"
    )]
    pub banner_url: Option<String>,
}

impl From<&PerMessageProfileView> for LookOut {
    fn from(profile: &PerMessageProfileView) -> Self {
        Self {
            pronouns: profile.pronouns.iter().map(Into::into).collect(),
            colors: ColorsOut::new(
                profile.color_on_light.clone(),
                profile.color_on_dark.clone(),
            ),
            biography: profile.biography.clone(),
            banner_url: profile.banner_url.clone(),
        }
    }
}

const MAX_FIELD_BYTES: usize = 255;

fn clamp_field(value: &str) -> String {
    value
        .chars()
        .filter(|character| *character != '\0')
        .scan(0usize, |used, character| {
            let next = *used + character.len_utf8();
            if next > MAX_FIELD_BYTES {
                return None;
            }
            *used = next;
            Some(character)
        })
        .collect()
}

#[derive(Serialize)]
struct ProfileOut {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    displayname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    avatar_url: Option<String>,
    #[serde(flatten)]
    look: LookOut,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    has_fallback: bool,
}

pub(crate) fn profile_value(profile: &PerMessageProfileView) -> Value {
    let out = ProfileOut {
        id: profile
            .id
            .as_deref()
            .map(clamp_field)
            .filter(|id| !id.is_empty()),
        displayname: profile
            .display_name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(clamp_field),
        avatar_url: profile.avatar_url.clone(),
        look: profile.into(),
        has_fallback: profile.has_fallback,
    };
    // Strings, bools and lists of them always serialize.
    serde_json::to_value(out).unwrap_or_default()
}

pub(crate) fn without_fallback(profile: &PerMessageProfileView) -> PerMessageProfileView {
    PerMessageProfileView {
        has_fallback: false,
        ..profile.clone()
    }
}

fn plain_html(text: &str) -> String {
    let escaped = html_escape::encode_text(text);
    let mut out = String::with_capacity(escaped.len());
    let mut chars = escaped.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ' ' if chars.peek() == Some(&' ') => out.push_str("&nbsp;"),
            '\n' => out.push_str("<br/>"),
            c => out.push(c),
        }
    }
    out
}

pub(crate) fn fallback_body(
    body: &str,
    formatted: Option<&str>,
    profile: &PerMessageProfileView,
    edit: bool,
) -> Option<(String, String)> {
    if !profile.has_fallback {
        return None;
    }
    let name = profile
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(clamp_field)
        .filter(|name| !name.is_empty())?;

    let plain_prefix = format!("{name}: ");
    let html_prefix = format!(
        "<strong data-mx-profile-fallback>{}: </strong>",
        html_escape::encode_text(&name)
    );

    let (marker, body) = split_edit_marker(body, edit);
    let formatted = formatted.map(|html| split_edit_marker(html, edit).1.to_owned());
    let stripped = body.strip_prefix(&plain_prefix).unwrap_or(body);

    let formatted = match formatted {
        Some(html) if html.starts_with(&html_prefix) => html,
        Some(html) => format!("{html_prefix}{html}"),
        None => format!("{html_prefix}{}", plain_html(stripped)),
    };

    Some((
        format!("{marker}{plain_prefix}{stripped}"),
        format!("{marker}{formatted}"),
    ))
}

pub(crate) fn stamp_profile(content: &mut Value, profile: &PerMessageProfileView) {
    let Some(object) = content.as_object_mut() else {
        return;
    };

    let raw_body = object
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let raw_formatted = object
        .get("formatted_body")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);

    let edit = object.contains_key("m.new_content");
    let Some((body, formatted)) = fallback_body(&raw_body, raw_formatted.as_deref(), profile, edit)
    else {
        object.insert(
            PER_MESSAGE_PROFILE.to_owned(),
            profile_value(&without_fallback(profile)),
        );
        return;
    };

    object.insert(PER_MESSAGE_PROFILE.to_owned(), profile_value(profile));
    object.insert("format".to_owned(), "org.matrix.custom.html".into());
    object.insert("formatted_body".to_owned(), formatted.into());
    object.insert("body".to_owned(), body.into());
}

const EDIT_MARKER: &str = "* ";

fn split_edit_marker(value: &str, edit: bool) -> (&str, &str) {
    value
        .strip_prefix(EDIT_MARKER)
        .filter(|_| edit)
        .map_or(("", value), |rest| (EDIT_MARKER, rest))
}

fn ensure_empty_mentions(content: &mut Value) {
    if let Some(object) = content.as_object_mut() {
        object
            .entry("m.mentions")
            .or_insert_with(|| serde_json::json!({}));
    }
}

#[cfg(test)]
#[path = "message_profiles_tests.rs"]
mod tests;

impl Core {
    pub(crate) async fn edit_local_message(
        &self,
        room: &Room,
        transaction_id: &TransactionId,
        message: RoomMessageEventContentWithoutRelation,
        profile: Option<&PerMessageProfileView>,
    ) -> Result<bool, RpcError> {
        let (echoes, _updates) = room
            .send_queue()
            .subscribe()
            .await
            .or_failed(self, "edit_local_message")?;

        let Some((serialized, handle)) = echoes.into_iter().find_map(|echo| {
            if echo.transaction_id != *transaction_id {
                return None;
            }
            match echo.content {
                LocalEchoContent::Event {
                    serialized_event,
                    send_handle,
                    ..
                } => Some((serialized_event, send_handle)),
                _ => None,
            }
        }) else {
            return Ok(false);
        };

        let previous = serialized
            .raw()
            .0
            .deserialize_as_unchecked::<Value>()
            .or_failed(self, "edit_local_message")?;
        let mut value = serde_json::to_value(&message).or_failed(self, "edit_local_message")?;
        if let Some(object) = value.as_object_mut() {
            for key in [
                "m.relates_to",
                crate::link_previews::BUNDLED_LINK_PREVIEWS,
                crate::link_previews::LEGACY_BUNDLED_LINK_PREVIEWS,
            ] {
                if let Some(retained) = previous.get(key) {
                    object.insert(key.to_owned(), retained.clone());
                }
            }
        }
        if let Some(profile) = profile {
            stamp_profile(&mut value, profile);
        }
        ensure_empty_mentions(&mut value);

        let raw = Raw::<AnyMessageLikeEventContent>::from_json_string(value.to_string())
            .or_failed(self, "edit_local_message")?;

        handle
            .edit_raw(raw, "m.room.message".to_owned())
            .await
            .or_failed(self, "edit_local_message")
    }

    pub(crate) async fn edit_with_persona(
        &self,
        room: &Room,
        content: &AnyMessageLikeEventContent,
        profile: Option<&PerMessageProfileView>,
        forum_title: Option<String>,
        retained: Map<String, Value>,
    ) -> Result<(), RpcError> {
        let event_type = content.event_type().to_string();
        let title = crate::outgoing::forum_title_value(forum_title);
        let mut value = serde_json::to_value(content).or_failed(self, "edit_with_persona")?;

        let update = |content: &mut Value| {
            if let Some(profile) = profile {
                stamp_profile(content, profile);
            } else if let Some(object) = content.as_object_mut() {
                object.remove(PER_MESSAGE_PROFILE);
                object.remove("m.per_message_profile");
            }
            ensure_empty_mentions(content);
            if let (Some(title), Some(object)) = (&title, content.as_object_mut()) {
                object.insert(crate::view::FORUM_TITLE.to_owned(), title.clone());
            }
        };
        update(&mut value);
        if let Some(content) = value.get_mut("m.new_content") {
            update(content);
            if let Some(object) = content.as_object_mut() {
                object.extend(retained);
            }
        }

        let raw = Raw::<AnyMessageLikeEventContent>::from_json_string(value.to_string())
            .or_failed(self, "edit_with_persona")?;

        room.send_queue()
            .send_raw(raw, event_type)
            .await
            .or_failed(self, "edit_with_persona")?;

        Ok(())
    }
}
