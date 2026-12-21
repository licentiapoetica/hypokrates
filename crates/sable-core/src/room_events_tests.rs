use super::RelationsFilter;
use crate::{
    Core,
    protocol::{RpcCode, RpcError},
};
use matrix_sdk::{ruma::room_id, test_utils::mocks::MatrixMockServer};
use serde_json::json;
use std::sync::Arc;
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{method, path, path_regex, query_param},
};

#[test]
fn an_invalid_directory_user_does_not_fail_the_search() {
    use ruma::api::IncomingResponseExt as _;

    let body = json!({
        "results": [
            {"user_id": "@first:example.org", "display_name": "First"},
            {"user_id": "@broken:not a server"},
            {"user_id": "@fine:example.org"},
        ],
        "limited": true,
    })
    .to_string();

    let response = super::lenient_user_directory::Response::try_from_http_response(
        http::Response::new(body.as_bytes()),
    )
    .expect("the search parses");
    let users: Vec<_> = super::directory_entries(&response.results)
        .into_iter()
        .map(|user| user.user_id)
        .collect();

    assert_eq!(users, ["@first:example.org", "@fine:example.org"]);
    assert!(response.limited);
}

async fn core_with(server: &MatrixMockServer, client: matrix_sdk::Client) -> Arc<Core> {
    crate::test_support::signed_in_core(server, client).await.0
}

async fn delayed_events_server() -> (MatrixMockServer, matrix_sdk::Client) {
    let server = MatrixMockServer::new().await;
    let client = server.client_builder().no_server_versions().build().await;
    Mock::given(method("GET"))
        .and(path("/_matrix/client/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"versions": ["v1.13"], "unstable_features": {"org.matrix.msc4140": true}}),
        ))
        .mount(server.server())
        .await;
    (server, client)
}

#[tokio::test]
async fn a_server_without_the_delayed_events_capability_offers_no_scheduling() {
    let (server, client) = delayed_events_server().await;
    server
        .mock_get_homeserver_capabilities()
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"capabilities": {}})))
        .mount()
        .await;
    server
        .sync_joined_room(&client, room_id!("!nocap:example.org"))
        .await;
    let core = core_with(&server, client).await;

    assert!(
        !core
            .signed_in()
            .unwrap()
            .scheduling_supported()
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn a_stable_only_server_offers_no_user_scheduling_because_it_cannot_list() {
    let server = MatrixMockServer::new().await;
    let client = server.client_builder().no_server_versions().build().await;
    Mock::given(method("GET"))
        .and(path("/_matrix/client/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "versions": ["v1.13"],
            "unstable_features": {"org.matrix.msc4140.stable": true}
        })))
        .mount(server.server())
        .await;
    let room_id = room_id!("!stable:example.org");
    server.sync_joined_room(&client, room_id).await;
    let core = core_with(&server, client).await;
    let session = core.signed_in().unwrap();

    assert!(!session.scheduling_supported().await.unwrap());
    assert!(matches!(
        session
            .schedule_message(
                &room_id.to_owned(),
                ruma::events::room::message::RoomMessageEventContent::text_plain("later"),
                5000,
            )
            .await,
        Err(RpcError {
            code: RpcCode::DelayedEventsUnsupported,
            ..
        })
    ));
    assert!(session.delayed_events_support().await.unwrap().any());
}

#[tokio::test]
async fn relations_come_back_with_their_room_id_and_the_event_type_filter() {
    let server = MatrixMockServer::new().await;
    let client = server.client_builder().build().await;
    let room_id = room_id!("!relations:example.org");
    server.sync_joined_room(&client, room_id).await;
    Mock::given(method("GET"))
        .and(path_regex(
            "/_matrix/client/v1/rooms/.*/relations/.*/m.thread",
        ))
        .and(query_param("limit", "5"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "chunk": [
                {"type": "m.room.message", "event_id": "$a", "content": {}},
                {"type": "m.reaction", "event_id": "$b", "content": {}},
            ],
            "next_batch": "next"
        })))
        .expect(1)
        .mount(server.server())
        .await;
    let core = core_with(&server, client).await;
    let session = core.signed_in().unwrap();

    let relations = session
        .room_event_relations(
            &room_id.to_owned(),
            &"$parent".try_into().unwrap(),
            RelationsFilter {
                rel_type: Some("m.thread"),
                event_type: Some("m.room.message"),
                from: None,
                to: None,
                limit: Some(5),
                direction: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(relations.chunk.len(), 1);
    assert_eq!(relations.chunk[0]["event_id"], "$a");
    assert_eq!(relations.chunk[0]["room_id"], room_id.as_str());
    assert_eq!(relations.next_batch.as_deref(), Some("next"));
    assert!(relations.prev_batch.is_none());
}

#[tokio::test]
async fn turn_credentials_report_their_lifetime_in_milliseconds() {
    let server = MatrixMockServer::new().await;
    let client = server.client_builder().build().await;
    Mock::given(method("GET"))
        .and(path("/_matrix/client/v3/voip/turnServer"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "username": "u", "password": "p", "uris": ["turn:example.org"], "ttl": 86400
        })))
        .mount(server.server())
        .await;
    let core = core_with(&server, client).await;
    let session = core.signed_in().unwrap();

    let server = session.turn_server().await.unwrap();

    assert_eq!(server.username, "u");
    assert_eq!(server.uris, ["turn:example.org"]);
    assert_eq!(server.ttl_ms, 86_400_000);
}

#[tokio::test]
async fn a_homeserver_without_turn_has_no_servers() {
    let server = MatrixMockServer::new().await;
    let client = server.client_builder().build().await;
    Mock::given(method("GET"))
        .and(path("/_matrix/client/v3/voip/turnServer"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .mount(server.server())
        .await;
    let core = core_with(&server, client).await;
    let session = core.signed_in().unwrap();

    let server = session.turn_server().await.unwrap();

    assert_eq!(server.uris, Vec::<String>::new());
}
