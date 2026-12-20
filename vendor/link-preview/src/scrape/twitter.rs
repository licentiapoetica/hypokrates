use serde_json::Value;
use url::Url;

use super::{
    Fetch, FetchError, MAX_BODY_BYTES, Preview, Response, items, json_size, leading_digits,
    post_preview, public_media, public_text, text,
};
use crate::note::{Post, PostAuthor, PostMedia, PostMediaKind, PostStats, Sensitivity};

/// The tweet a link names, and the language its path asks for: fxtwitter links
/// end in a two-letter code, as in `/status/123/en`.
pub(super) fn post_id(url: &Url) -> Option<(&str, Option<&str>)> {
    let host = url.host_str()?;
    let host = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("mobile."))
        .unwrap_or(host);
    if !matches!(
        host,
        "twitter.com" | "x.com" | "fxtwitter.com" | "fixupx.com" | "vxtwitter.com" | "fixvx.com"
    ) {
        return None;
    }
    let segments: Vec<_> = url.path().strip_prefix('/')?.split('/').collect();
    let (id, rest) = match segments[..] {
        ["i", "web", "status" | "statuses", id, ref rest @ ..] => (id, rest),
        [user, "status" | "statuses", id, ref rest @ ..] if !user.is_empty() => (id, rest),
        _ => return None,
    };
    let id = leading_digits(id)?;
    let language = rest
        .first()
        .copied()
        .filter(|code| code.len() == 2 && code.bytes().all(|byte| byte.is_ascii_lowercase()));
    Some((id, language))
}

/// `Ok(None)` when the tweet does not exist, so the page may still preview it.
pub(super) async fn preview_post<F: Fetch>(
    fetch: &F,
    id: &str,
    language: Option<&str>,
) -> Result<Option<Preview>, FetchError> {
    let api = match language {
        Some(language) => format!("https://api.fxtwitter.com/status/{id}/{language}"),
        None => format!("https://api.fxtwitter.com/status/{id}"),
    };
    let Ok(api) = Url::parse(&api) else {
        return Ok(None);
    };
    let response = match fetch.get(&api, "application/json").await {
        Err(FetchError::Status(404)) => return Ok(None),
        response => response?,
    };
    let body = response
        .body(MAX_BODY_BYTES)
        .await
        .and_then(|body| serde_json::from_slice::<Value>(&body).ok());
    Ok(body
        .as_ref()
        .and_then(|body| body.get("tweet"))
        .filter(|tweet| tweet.is_object())
        .map(|tweet| post_preview(tweet_post(tweet, true), "X")))
}

fn tweet_post(tweet: &Value, with_quote: bool) -> Post {
    let author = tweet.get("author");
    let handle = public_text(text(author, "screen_name"));
    let photos = items(tweet.pointer("/media/photos")).filter_map(|photo| {
        Some(PostMedia {
            kind: PostMediaKind::Image,
            url: Some(public_media(text(photo, "url"))?),
            width: json_size(photo.get("width")),
            height: json_size(photo.get("height")),
            alt: public_text(text(photo, "altText")),
            ..PostMedia::default()
        })
    });
    let videos = items(tweet.pointer("/media/videos")).filter_map(|video| {
        let kind = if text(video, "type") == Some("gif") {
            PostMediaKind::Gif
        } else {
            PostMediaKind::Video
        };
        Some(PostMedia {
            kind,
            url: Some(public_media(text(video, "url"))?),
            mime: public_text(text(video, "format")),
            width: json_size(video.get("width")),
            height: json_size(video.get("height")),
            poster: public_media(text(video, "thumbnail_url")),
            ..PostMedia::default()
        })
    });
    let count = |key: &str| tweet.get(key).and_then(Value::as_u64);
    let translation = tweet.get("translation");
    let translated = public_text(text(translation, "text"));
    Post {
        url: public_media(text(tweet, "url")),
        author: PostAuthor {
            name: public_text(text(author, "name")),
            avatar: public_media(text(author, "avatar_url")),
            url: handle
                .as_ref()
                .map(|handle| format!("https://x.com/{handle}")),
            handle,
            ..PostAuthor::default()
        },
        text: translated
            .clone()
            .or_else(|| public_text(text(tweet, "text"))),
        translated_from: translated.and_then(|_| public_text(text(translation, "source_lang"))),
        created_at: count("created_timestamp").and_then(|seconds| seconds.checked_mul(1000)),
        media: photos.chain(videos).collect(),
        stats: Some(PostStats {
            replies: count("replies"),
            reposts: count("retweets"),
            likes: count("likes"),
        }),
        sensitivity: tweet
            .get("possibly_sensitive")
            .and_then(Value::as_bool)
            .unwrap_or(false)
            .then_some(Sensitivity::Inappropriate),
        sensitivity_reason: None,
        quote: tweet
            .get("quote")
            .filter(|quote| with_quote && quote.is_object())
            .map(|quote| Box::new(tweet_post(quote, false))),
    }
}
