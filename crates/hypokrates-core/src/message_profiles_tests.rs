use super::{ensure_empty_mentions, fallback_body, profile_value, stamp_profile};
use crate::protocol::PerMessageProfileView;
use serde_json::json;

fn profile(display_name: &str, has_fallback: bool) -> PerMessageProfileView {
    PerMessageProfileView {
        id: Some("kris".to_owned()),
        display_name: Some(display_name.to_owned()),
        avatar_url: None,
        pronouns: Vec::new(),
        color_on_light: None,
        color_on_dark: None,
        has_fallback,
        biography: None,
        banner_url: None,
    }
}

#[test]
fn persona_edits_add_an_empty_m_mentions_without_overwriting_mentions() {
    let mut without_mentions = json!({ "msgtype": "m.text", "body": "hello" });
    ensure_empty_mentions(&mut without_mentions);
    assert_eq!(without_mentions["m.mentions"], json!({}));

    let mut with_mentions = json!({ "m.mentions": { "room": true } });
    ensure_empty_mentions(&mut with_mentions);
    assert_eq!(with_mentions["m.mentions"], json!({ "room": true }));
}

#[test]
fn a_message_opening_with_a_bullet_is_not_an_edit() {
    let (body, formatted) = fallback_body(
        "* one\n* two",
        Some("<ul><li>one</li><li>two</li></ul>"),
        &profile("Kris", true),
        false,
    )
    .unwrap();

    assert_eq!(body, "Kris: * one\n* two");
    assert_eq!(
        formatted,
        "<strong data-mx-profile-fallback>Kris: </strong><ul><li>one</li><li>two</li></ul>"
    );
}

#[test]
fn an_edit_keeps_its_marker_ahead_of_the_prefix() {
    let mut content = json!({
        "msgtype": "m.text",
        "body": "* * one",
        "format": "org.matrix.custom.html",
        "formatted_body": "* <ul><li>one</li></ul>",
        "m.new_content": {
            "msgtype": "m.text",
            "body": "* one",
            "format": "org.matrix.custom.html",
            "formatted_body": "<ul><li>one</li></ul>",
        },
    });
    let persona = profile("Kris", true);
    stamp_profile(&mut content, &persona);
    stamp_profile(&mut content["m.new_content"], &persona);

    assert_eq!(content["body"], "* Kris: * one");
    assert_eq!(
        content["formatted_body"],
        "* <strong data-mx-profile-fallback>Kris: </strong><ul><li>one</li></ul>"
    );
    assert_eq!(content["m.new_content"]["body"], "Kris: * one");
    assert_eq!(
        content["m.new_content"]["formatted_body"],
        "<strong data-mx-profile-fallback>Kris: </strong><ul><li>one</li></ul>"
    );
}

#[test]
fn the_fallback_prefixes_both_bodies_once() {
    let mut content = json!({ "msgtype": "m.text", "body": "hello" });
    stamp_profile(&mut content, &profile("Kris", true));

    assert_eq!(content["body"], "Kris: hello");
    assert_eq!(content["format"], "org.matrix.custom.html");
    assert_eq!(
        content["formatted_body"],
        "<strong data-mx-profile-fallback>Kris: </strong>hello"
    );

    stamp_profile(&mut content, &profile("Kris", true));
    assert_eq!(content["body"], "Kris: hello");
    assert_eq!(
        content["formatted_body"],
        "<strong data-mx-profile-fallback>Kris: </strong>hello"
    );
}

#[test]
fn a_name_with_markup_is_escaped_in_the_fallback() {
    let mut content = json!({ "msgtype": "m.text", "body": "hi" });
    stamp_profile(&mut content, &profile("<b>Kris</b>", true));

    assert_eq!(
        content["formatted_body"],
        "<strong data-mx-profile-fallback>&lt;b&gt;Kris&lt;/b&gt;: </strong>hi"
    );
}

#[test]
fn without_a_fallback_only_the_profile_is_attached() {
    let mut content = json!({ "msgtype": "m.text", "body": "hello" });
    stamp_profile(&mut content, &profile("Kris", false));

    assert_eq!(content["body"], "hello");
    assert!(content.get("formatted_body").is_none());
    assert_eq!(
        content["com.beeper.per_message_profile"]["displayname"],
        "Kris"
    );
    assert!(
        content["com.beeper.per_message_profile"]
            .get("has_fallback")
            .is_none()
    );
}

#[test]
fn a_nameless_profile_does_not_claim_a_fallback_it_cannot_write() {
    let mut nameless = profile("Kris", true);
    nameless.display_name = None;

    let mut content = json!({ "msgtype": "m.text", "body": "hello" });
    stamp_profile(&mut content, &nameless);

    assert_eq!(content["body"], "hello");
    assert!(
        content["com.beeper.per_message_profile"]
            .get("has_fallback")
            .is_none()
    );
    assert!(fallback_body("hello", None, &nameless, false).is_none());
}

#[test]
fn a_plain_persona_message_keeps_runs_of_spaces_in_its_html() {
    let (body, formatted) =
        fallback_body("a    b\nc", None, &profile("Kris", true), false).unwrap();

    assert_eq!(body, "Kris: a    b\nc");
    assert_eq!(
        formatted,
        "<strong data-mx-profile-fallback>Kris: </strong>a&nbsp;&nbsp;&nbsp; b<br/>c"
    );
}

#[test]
fn oversized_fields_are_clamped_on_a_char_boundary() {
    let mut long = profile(&"é".repeat(200), true);
    long.id = Some("k".repeat(300));

    let stamped = profile_value(&long);
    let name = stamped["displayname"].as_str().expect("a display name");

    assert!(name.len() <= 255);
    assert_eq!(name.chars().count(), 127);
    assert_eq!(stamped["id"].as_str().expect("an id").len(), 255);
}

#[test]
fn a_null_byte_never_reaches_the_wire() {
    let profile = profile("Kr\0is", true);
    let stamped = profile_value(&profile);

    assert_eq!(stamped["displayname"], "Kris");
}
