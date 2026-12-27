/// The notification text of a message's content, without a per-message profile's fallback prefix,
/// and the emotes placed in it.
pub(crate) fn push_preview_parts(
    content: &serde_json::Value,
) -> Option<(String, Vec<crate::matrix_html::PreviewEmote>)> {
    use crate::matrix_html::{preview, strip_profile_fallback_body, strip_profile_fallback_html};

    let body = content.get("body")?.as_str()?;
    let fallback = crate::view::per_message_profile(Some(content))
        .filter(|profile| profile.has_fallback)
        .and_then(|profile| profile.display_name);
    let body = strip_profile_fallback_body(body, fallback.as_deref());
    let formatted = content
        .get("format")
        .and_then(serde_json::Value::as_str)
        .filter(|format| *format == "org.matrix.custom.html")
        .and_then(|_| content.get("formatted_body")?.as_str())
        .filter(|formatted| !formatted.trim().is_empty())
        .map(|formatted| strip_profile_fallback_html(formatted, fallback.as_deref()));
    Some(preview(&body, formatted.as_deref()))
}
