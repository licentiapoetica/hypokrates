use futures_util::future::join;
use serde_json::Value;
use url::Url;

use super::{Fetch, Preview, fetch_json, items, json_size, post_preview, public_text, text};
use crate::note::{Post, PostAuthor, PostMedia, PostMediaKind, PostStats, Sensitivity};
use crate::public_url::parse_public_url;
use crate::time::rfc3339_millis;

const APPVIEWS: [&str; 4] = [
    "bsky.app",
    "witchsky.app",
    "blacksky.community",
    "reddwarf.app",
];

const POST_COLLECTION: &str = "app.bsky.feed.post";

struct Repo {
    did: String,
    handle: String,
    pds: Url,
}

pub(super) fn post_link(url: &Url) -> Option<(&str, &str)> {
    if !APPVIEWS.contains(&url.host_str()?) {
        return None;
    }
    match url.path_segments()?.collect::<Vec<_>>()[..] {
        ["profile", repo, "post", key, ..] if !repo.is_empty() && !key.is_empty() => {
            Some((repo, key))
        }
        _ => None,
    }
}

pub(super) async fn preview_post<F: Fetch>(fetch: &F, repo: &str, key: &str) -> Option<Preview> {
    let repo = resolve(fetch, repo).await?;
    let (post, stats) = join(read_post(fetch, &repo, key), stats(fetch, &repo.did, key)).await;
    let (mut post, quoted) = post?;
    post.stats = stats;
    if let Some((quoted_repo, quoted_key)) = quoted.as_deref().and_then(at_uri)
        && let Some(quoted_repo) = resolve(fetch, quoted_repo).await
        && let Some((quote, _)) = read_post(fetch, &quoted_repo, quoted_key).await
    {
        post.quote = Some(Box::new(quote));
    }
    Some(post_preview(post, "Bluesky"))
}

async fn resolve<F: Fetch>(fetch: &F, repo: &str) -> Option<Repo> {
    let mut url =
        Url::parse("https://slingshot.microcosm.blue/xrpc/com.bad-example.identity.resolveMiniDoc")
            .ok()?;
    url.query_pairs_mut().append_pair("identifier", repo);
    let doc = fetch_json(fetch, &url, "application/json").await?;
    Some(Repo {
        did: text(&doc, "did")?.to_owned(),
        handle: text(&doc, "handle")?.to_owned(),
        pds: parse_public_url(text(&doc, "pds")?, None)?,
    })
}

async fn record<F: Fetch>(fetch: &F, repo: &Repo, collection: &str, key: &str) -> Option<Value> {
    let mut url = repo.pds.join("/xrpc/com.atproto.repo.getRecord").ok()?;
    url.query_pairs_mut()
        .append_pair("repo", &repo.did)
        .append_pair("collection", collection)
        .append_pair("rkey", key);
    fetch_json(fetch, &url, "application/json")
        .await?
        .get("value")
        .filter(|value| value.is_object())
        .cloned()
}

fn blob_cid(blob: Option<&Value>) -> Option<&str> {
    let blob = blob?;
    blob.pointer("/ref/$link")
        .or_else(|| blob.get("cid"))
        .and_then(Value::as_str)
        .filter(|cid| !cid.is_empty() && cid.bytes().all(|byte| byte.is_ascii_alphanumeric()))
}

fn blob_url(repo: &Repo, blob: Option<&Value>) -> Option<String> {
    let cid = blob_cid(blob)?;
    let mut url = repo.pds.join("/xrpc/com.atproto.sync.getBlob").ok()?;
    url.query_pairs_mut()
        .append_pair("did", &repo.did)
        .append_pair("cid", cid);
    Some(url.into())
}

fn cdn_image(preset: &str, repo: &Repo, blob: Option<&Value>) -> Option<String> {
    let cid = blob_cid(blob)?;
    Some(format!(
        "https://cdn.bsky.app/img/{preset}/plain/{}/{cid}@webp",
        repo.did
    ))
}

fn video_thumbnail(repo: &Repo, blob: Option<&Value>) -> Option<String> {
    let cid = blob_cid(blob)?;
    let mut url = Url::parse("https://video.bsky.app/watch/").ok()?;
    url.path_segments_mut()
        .ok()?
        .pop_if_empty()
        .extend([repo.did.as_str(), cid, "thumbnail.jpg"]);
    Some(url.into())
}

/// The post and the at:// URI of the post it quotes.
async fn read_post<F: Fetch>(fetch: &F, repo: &Repo, key: &str) -> Option<(Post, Option<String>)> {
    let (record, profile) = join(
        record(fetch, repo, POST_COLLECTION, key),
        record(fetch, repo, "app.bsky.actor.profile", "self"),
    )
    .await;
    let record = record?;
    let profile = profile.as_ref();
    let embed = record.get("embed");
    let (media, quoted) = match text(embed, "$type") {
        Some("app.bsky.embed.recordWithMedia") => (
            embed.and_then(|embed| embed.get("media")),
            embed.and_then(|embed| embed.pointer("/record/record/uri")),
        ),
        Some("app.bsky.embed.record") => {
            (None, embed.and_then(|embed| embed.pointer("/record/uri")))
        }
        _ => (embed, None),
    };
    let post = Post {
        url: Some(format!(
            "https://bsky.app/profile/{}/post/{key}",
            repo.handle
        )),
        author: PostAuthor {
            name: public_text(text(profile, "displayName")),
            avatar: cdn_image(
                "avatar_thumbnail",
                repo,
                profile.and_then(|profile| profile.get("avatar")),
            ),
            url: Some(format!("https://bsky.app/profile/{}", repo.handle)),
            handle: Some(repo.handle.clone()),
            ..PostAuthor::default()
        },
        text: public_text(text(&record, "text")),
        translated_from: None,
        created_at: text(&record, "createdAt").and_then(rfc3339_millis),
        media: embed_media(repo, media),
        stats: None,
        sensitivity: self_label(&record),
        sensitivity_reason: None,
        quote: None,
    };
    Some((post, quoted.and_then(Value::as_str).map(ToOwned::to_owned)))
}

/// The strongest warning among the labels the author put on the post.
fn self_label(record: &Value) -> Option<Sensitivity> {
    let labels = record.pointer("/labels/values")?.as_array()?;
    let values: Vec<_> = labels
        .iter()
        .filter_map(|label| text(label, "val"))
        .collect();
    if values
        .iter()
        .any(|value| matches!(*value, "porn" | "sexual" | "nudity"))
    {
        Some(Sensitivity::Inappropriate)
    } else if values.contains(&"graphic-media") {
        Some(Sensitivity::Graphic)
    } else {
        None
    }
}

fn aspect(value: &Value, side: &str) -> Option<u64> {
    json_size(value.pointer(&format!("/aspectRatio/{side}")))
}

fn embed_media(repo: &Repo, embed: Option<&Value>) -> Vec<PostMedia> {
    let Some(embed) = embed else {
        return Vec::new();
    };
    match text(embed, "$type") {
        Some("app.bsky.embed.images") => items(embed.get("images"))
            .filter_map(|image| {
                let blob = image.get("image");
                Some(PostMedia {
                    kind: PostMediaKind::Image,
                    url: Some(cdn_image("feed_fullsize", repo, blob)?),
                    mime: Some("image/webp".to_owned()),
                    width: aspect(image, "width"),
                    height: aspect(image, "height"),
                    alt: public_text(text(image, "alt")),
                    ..PostMedia::default()
                })
            })
            .collect(),
        Some("app.bsky.embed.video") => {
            let blob = embed.get("video");
            let kind = if text(embed, "presentation") == Some("gif") {
                PostMediaKind::Gif
            } else {
                PostMediaKind::Video
            };
            blob_url(repo, blob)
                .map(|url| PostMedia {
                    kind,
                    url: Some(url),
                    mime: public_text(text(blob, "mimeType")),
                    width: aspect(embed, "width"),
                    height: aspect(embed, "height"),
                    alt: public_text(text(embed, "alt")),
                    poster: video_thumbnail(repo, blob),
                    ..PostMedia::default()
                })
                .into_iter()
                .collect()
        }
        _ => Vec::new(),
    }
}

pub(super) fn at_uri(uri: &str) -> Option<(&str, &str)> {
    match uri.strip_prefix("at://")?.split('/').collect::<Vec<_>>()[..] {
        [repo, POST_COLLECTION, key, ..] if !repo.is_empty() && !key.is_empty() => {
            Some((repo, key))
        }
        _ => None,
    }
}

async fn stats<F: Fetch>(fetch: &F, did: &str, key: &str) -> Option<PostStats> {
    let mut url = Url::parse("https://constellation.microcosm.blue/links/all").ok()?;
    url.query_pairs_mut()
        .append_pair("target", &format!("at://{did}/{POST_COLLECTION}/{key}"));
    let body = fetch_json(fetch, &url, "application/json").await?;
    let links = body.get("links");
    let count = |pointer: &str| {
        links
            .and_then(|links| links.pointer(pointer))
            .and_then(Value::as_u64)
    };
    Some(PostStats {
        replies: count("/app.bsky.feed.post/.reply.root.uri/records"),
        reposts: count("/app.bsky.feed.repost/.subject.uri/distinct_dids"),
        likes: count("/app.bsky.feed.like/.subject.uri/distinct_dids"),
    })
}
