use serde_json::Value;
use url::Url;

use super::html::html_text;
use super::{Fetch, fetch_json, items, json_size, public_text, text};
use crate::note::{Post, PostAuthor, PostMedia, PostMediaKind, PostStats, Sensitivity};
use crate::public_url::parse_public_url;
use crate::time::rfc3339_millis;

const ACCEPT: &str = "application/activity+json";

pub(super) async fn note<F: Fetch>(fetch: &F, url: &Url) -> Option<Post> {
    let (mut post, quote) = read(fetch, url).await?;
    if let Some(quote) = quote
        && let Some((quoted, _)) = read(fetch, &quote).await
    {
        post.quote = Some(Box::new(quoted));
    }
    Some(post)
}

fn id(value: Option<&Value>) -> Option<&str> {
    match value? {
        Value::String(id) => Some(id),
        Value::Array(ids) => ids.iter().find_map(|value| id(Some(value))),
        object @ Value::Object(_) => text(object, "id"),
        _ => None,
    }
}

fn link(value: Option<&Value>) -> Option<&str> {
    match value? {
        Value::String(link) => Some(link),
        Value::Array(links) => links.iter().find_map(|value| link(Some(value))),
        object @ Value::Object(_) => text(object, "href").or_else(|| text(object, "url")),
        _ => None,
    }
}

fn total(object: &Value, key: &str) -> Option<u64> {
    object.get(key)?.get("totalItems")?.as_u64()
}

/// The note and the URL of the note it quotes.
async fn read<F: Fetch>(fetch: &F, url: &Url) -> Option<(Post, Option<Url>)> {
    let object = fetch_json(fetch, url, ACCEPT).await?;
    if !matches!(
        text(&object, "type"),
        Some("Note" | "Article" | "Page" | "Question")
    ) {
        return None;
    }
    let public = |value: Option<&str>| parse_public_url(value?, Some(url));
    let actor = match public(id(object.get("attributedTo"))) {
        Some(actor) => fetch_json(fetch, &actor, ACCEPT)
            .await
            .map(|profile| (actor, profile)),
        None => None,
    };
    let author = actor
        .as_ref()
        .map_or_else(PostAuthor::default, |(actor, profile)| PostAuthor {
            name: public_text(text(profile, "name")),
            handle: text(profile, "preferredUsername")
                .zip(actor.host_str())
                .map(|(name, host)| format!("{name}@{host}")),
            avatar: public(link(profile.get("icon"))).map(String::from),
            url: public(link(profile.get("url"))).map(String::from),
            ..PostAuthor::default()
        });
    let summary = public_text(text(&object, "summary"));
    let sensitive = object.get("sensitive").and_then(Value::as_bool) == Some(true);
    let stats = PostStats {
        replies: total(&object, "replies"),
        reposts: total(&object, "shares"),
        likes: total(&object, "likes"),
    };
    let quote = ["quoteUrl", "quoteUri", "_misskey_quote", "quote"]
        .iter()
        .find_map(|key| public(id(object.get(*key))));
    let post = Post {
        url: public(
            link(object.get("url"))
                .or_else(|| id(Some(&object)))
                .or(Some(url.as_str())),
        )
        .map(String::from),
        author,
        text: text(&object, "content")
            .map(html_text)
            .filter(|content| !content.is_empty())
            .or_else(|| public_text(text(&object, "name"))),
        translated_from: None,
        created_at: text(&object, "published").and_then(rfc3339_millis),
        media: items(object.get("attachment"))
            .filter_map(|file| attachment(file, url))
            .collect(),
        stats: (stats != PostStats::default()).then_some(stats),
        sensitivity: (sensitive || summary.is_some()).then_some(Sensitivity::Inappropriate),
        sensitivity_reason: summary,
        quote: None,
    };
    Some((post, quote))
}

fn attachment(file: &Value, base: &Url) -> Option<PostMedia> {
    let mime = public_text(text(file, "mediaType"));
    let kind = match (mime.as_deref(), text(file, "type")) {
        (Some(mime), _) if mime.starts_with("image/") => PostMediaKind::Image,
        (Some(mime), _) if mime.starts_with("video/") => PostMediaKind::Video,
        (None, Some("Image")) => PostMediaKind::Image,
        (None, Some("Video")) => PostMediaKind::Video,
        _ => return None,
    };
    let poster = link(file.get("icon"))
        .filter(|_| kind == PostMediaKind::Video)
        .and_then(|icon| parse_public_url(icon, Some(base)))
        .map(String::from);
    Some(PostMedia {
        kind,
        url: Some(parse_public_url(link(file.get("url"))?, Some(base))?.into()),
        mime,
        width: json_size(file.get("width")),
        height: json_size(file.get("height")),
        alt: public_text(text(file, "name")),
        poster,
        ..PostMedia::default()
    })
}
