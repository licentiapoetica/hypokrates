use matrix_sdk::ruma::events::AnySyncTimelineEvent;
use matrix_sdk::ruma::push::{ConditionalPushRule, Ruleset};
use matrix_sdk::ruma::serde::Raw;
use matrix_sdk::ruma::{EventId, room_id, user_id};
use matrix_sdk::test_utils::mocks::MatrixMockServer;
use matrix_sdk_test::JoinedRoomBuilder;
use serde_json::json;

use super::fetch_push_event;
use crate::preview::describe;
use crate::protocol::PushFetchView;

fn event(value: &serde_json::Value) -> AnySyncTimelineEvent {
    Raw::<AnySyncTimelineEvent>::from_json_string(value.to_string())
        .expect("the fixture is valid JSON")
        .deserialize()
        .expect("the fixture is a timeline event")
}

const ROOM: &str = "!cold:example.org";

struct Fixture {
    client: matrix_sdk::Client,
    server: MatrixMockServer,
}

impl Fixture {
    async fn new(joined: JoinedRoomBuilder, rules: Option<Ruleset>) -> Self {
        let server = MatrixMockServer::new().await;
        server.mock_versions().ok().mount().await;
        let client = server
            .client_builder()
            .logged_in_with_token(
                "test-token".to_owned(),
                user_id!("@alice:example.org").to_owned(),
                "A".into(),
            )
            .build()
            .await;
        server
            .mock_sync()
            .ok_and_run(&client, |builder| {
                if let Some(rules) = rules {
                    builder.add_global_account_data(
                        matrix_sdk_test::event_factory::EventFactory::new().push_rules(rules),
                    );
                }
                builder.add_joined_room(joined);
            })
            .await;
        Self { client, server }
    }

    async fn fetch(&self, event_id: &str) -> PushFetchView {
        let sync_service = std::sync::Arc::new(
            matrix_sdk_ui::sync_service::SyncService::builder(self.client.clone())
                .build()
                .await
                .unwrap(),
        );
        fetch_push_event(
            &self.client,
            sync_service,
            &ruma::RoomId::parse(ROOM).unwrap(),
            &EventId::parse(event_id).unwrap(),
        )
        .await
    }
}

async fn fetch(fixture: &Fixture, event: serde_json::Value) -> PushFetchView {
    let _mocks = mount_fetch(fixture, &event, false).await;
    fixture.fetch(event["event_id"].as_str().unwrap()).await
}

async fn mount_fetch(
    fixture: &Fixture,
    event: &serde_json::Value,
    encrypted: bool,
) -> (wiremock::MockGuard, wiremock::MockGuard) {
    use matrix_sdk::deserialized_responses::TimelineEvent;
    use matrix_sdk::test_utils::mocks::RoomContextResponseTemplate;

    let mut event = event.clone();
    event["room_id"] = ROOM.into();
    let event = TimelineEvent::from_plaintext(Raw::from_json_string(event.to_string()).unwrap());
    let context = fixture
        .server
        .mock_room_event_context()
        .expect_any_access_token()
        .ok(RoomContextResponseTemplate::new(event))
        .mount_as_scoped()
        .await;
    let encryption = fixture
        .server
        .mock_room_state_encryption()
        .expect_any_access_token();
    let encryption = if encrypted {
        encryption.encrypted()
    } else {
        encryption.plain()
    }
    .mount_as_scoped()
    .await;
    (context, encryption)
}

fn room_with_members() -> JoinedRoomBuilder {
    let factory = matrix_sdk_test::event_factory::EventFactory::new()
        .room(room_id!("!cold:example.org"))
        .sender(user_id!("@sender:example.org"));
    JoinedRoomBuilder::new(room_id!("!cold:example.org"))
        .add_state_event(factory.member(user_id!("@alice:example.org")))
        .add_state_event(factory.member(user_id!("@sender:example.org")))
        .add_state_event(factory.power_levels())
}

fn room_without_me() -> JoinedRoomBuilder {
    let factory = matrix_sdk_test::event_factory::EventFactory::new()
        .room(room_id!("!cold:example.org"))
        .sender(user_id!("@sender:example.org"));
    JoinedRoomBuilder::new(room_id!("!cold:example.org"))
        .add_state_event(factory.member(user_id!("@sender:example.org")))
        .add_state_event(factory.power_levels())
}

fn pushes_every_encrypted_event() -> Ruleset {
    let mut rules = Ruleset::server_default(user_id!("@alice:example.org"));
    rules.override_.insert(
        serde_json::from_value::<ConditionalPushRule>(json!({
            "rule_id": ".org.matrix.msc4028.encrypted_event",
            "default": true,
            "enabled": true,
            "conditions": [{"kind": "event_match", "key": "type", "pattern": "m.room.encrypted"}],
            "actions": ["notify"],
        }))
        .unwrap(),
    );
    rules
}

#[tokio::test]
async fn a_pushed_event_whose_rules_cannot_be_evaluated_is_still_fetched() {
    let fixture = Fixture::new(room_without_me(), None).await;
    let message = json!({"type": "m.room.message", "event_id": "$unevaluated",
        "sender": "@sender:example.org", "origin_server_ts": 1,
        "content": {"msgtype": "m.text", "body": "rules unknown"}});
    let _mocks = mount_fetch(&fixture, &message, false).await;

    let fetched = fixture.fetch("$unevaluated").await;

    assert!(
        matches!(fetched, PushFetchView::Event { .. }),
        "{fetched:?}"
    );
}

#[tokio::test]
async fn an_unevaluated_encrypted_event_is_discarded_when_every_encrypted_event_is_pushed() {
    let fixture = Fixture::new(room_without_me(), Some(pushes_every_encrypted_event())).await;
    let message = json!({"type": "m.room.message", "event_id": "$unevaluated",
        "sender": "@sender:example.org", "origin_server_ts": 1,
        "content": {"msgtype": "m.text", "body": "rules unknown"}});
    let _mocks = mount_fetch(&fixture, &message, true).await;

    let fetched = fixture.fetch("$unevaluated").await;

    assert!(matches!(fetched, PushFetchView::Discard), "{fetched:?}");
}

#[tokio::test]
async fn a_push_in_a_joined_room_is_fetched_without_syncing_account_data() {
    let fixture = Fixture::new(room_with_members(), None).await;
    let _sync = fixture
        .server
        .mock_sliding_sync()
        .ok(ruma::api::client::sync::sync_events::msc4186::Response::new("1".to_owned()))
        .never()
        .mount_as_scoped()
        .await;
    let message = json!({"type": "m.room.message", "event_id": "$context",
        "sender": "@sender:example.org", "origin_server_ts": 1,
        "content": {"msgtype": "m.text", "body": "one request"}});

    let PushFetchView::Event { event } = fetch(&fixture, message).await else {
        panic!("a push in a joined room must be fetched");
    };
    assert_eq!(event.content["body"], "one request");
}

#[tokio::test]
async fn a_fetched_push_from_an_ignored_sender_is_discarded() {
    let fixture = Fixture::new(room_with_members(), None).await;
    let client = &fixture.client;
    fixture
        .server
        .mock_sync()
        .ok_and_run(client, |builder| {
            builder.add_global_account_data(
                matrix_sdk_test::event_factory::EventFactory::new()
                    .ignored_user_list([user_id!("@sender:example.org").to_owned()]),
            );
        })
        .await;
    let message = json!({"type": "m.room.message", "event_id": "$ignored",
        "sender": "@sender:example.org", "origin_server_ts": 1,
        "content": {"msgtype": "m.text", "body": "ignored"}});

    let fetched = fetch(&fixture, message).await;

    assert!(matches!(fetched, PushFetchView::Discard), "{fetched:?}");
}

#[tokio::test]
async fn an_event_id_only_push_is_fetched_in_the_shape_of_a_rich_payload() {
    let fixture = Fixture::new(room_with_members(), None).await;
    let message = json!({"type": "m.room.message", "event_id": "$fetched",
        "sender": "@sender:example.org", "origin_server_ts": 1,
        "content": {"msgtype": "m.text", "body": "fetched by id"}});

    let PushFetchView::Event { event } = fetch(&fixture, message).await else {
        panic!("a push that names only its event must be fetched");
    };
    let payload = serde_json::to_value(&event).unwrap();
    assert_eq!(payload["type"], "m.room.message");
    assert_eq!(payload["content"]["body"], "fetched by id");
    assert_eq!(payload["sender"], "@sender:example.org");
    assert_ne!(event.room_name, "");
    assert!(!event.noisy);
}

#[tokio::test]
async fn a_fetched_mention_is_noisy() {
    let fixture = Fixture::new(room_with_members(), None).await;
    let message = json!({"type": "m.room.message", "event_id": "$mention",
        "sender": "@sender:example.org", "origin_server_ts": 1,
        "content": {"msgtype": "m.text", "body": "alice?",
            "m.mentions": {"user_ids": ["@alice:example.org"]}}});

    let PushFetchView::Event { event } = fetch(&fixture, message).await else {
        panic!("a mention must notify");
    };
    assert!(event.noisy);
}

#[test]
fn a_custom_emoji_shows_its_shortcode_and_the_quoted_reply_is_dropped() {
    let content = json!({"msgtype": "m.text", "body": "> <@a:x> q\n\nhi :blob:",
        "format": "org.matrix.custom.html",
        "formatted_body": "<mx-reply><blockquote>q</blockquote></mx-reply>hi <img data-mx-emoticon src=\"mxc://example.org/blob\" alt=\":blob:\">"});
    assert_eq!(super::push_preview_parts(&content).unwrap().0, "hi :blob:");
}

fn stub(event_type: &str, content: &serde_json::Value) -> serde_json::Value {
    json!({
        "type": event_type,
        "content": content,
        "event_id": "$1:example.org",
        "sender": "@alice:example.org",
        "origin_server_ts": 0,
    })
}

#[test]
fn every_notifiable_event_says_something() {
    let cases = [
        stub(
            "m.room.message",
            &json!({"msgtype": "m.text", "body": "hello"}),
        ),
        stub(
            "m.room.message",
            &json!({"msgtype": "m.image", "body": "cat.png", "url": "mxc://example.org/2"}),
        ),
        stub(
            "m.room.message",
            &json!({"msgtype": "dm.filament.gallery", "body": "", "itemtypes": [{"itemtype": "m.image", "body": "cat.png", "url": "mxc://example.org/3"}]}),
        ),
        stub(
            "m.room.encrypted",
            &json!({"algorithm": "m.megolm.v1.aes-sha2", "ciphertext": "x", "sender_key": "k", "device_id": "D", "session_id": "s"}),
        ),
        stub(
            "m.sticker",
            &json!({"body": "wave", "url": "mxc://example.org/1", "info": {"w": 1, "h": 1, "mimetype": "image/png", "size": 1}}),
        ),
        stub(
            "m.reaction",
            &json!({"m.relates_to": {"rel_type": "m.annotation", "event_id": "$0:example.org", "key": "👍"}}),
        ),
        stub(
            "org.matrix.msc3381.poll.start",
            &json!({"org.matrix.msc3381.poll.start": {"question": {"org.matrix.msc1767.text": "Lunch?"}, "answers": [{"id": "a", "org.matrix.msc1767.text": "Yes"}]}}),
        ),
        stub("m.room.topic", &json!({"topic": "hi"})),
    ];

    for case in cases {
        let body = describe(&event(&case));
        assert!(
            !body.is_empty(),
            "a notification for {case} would read as a bare sender name"
        );
    }
}
