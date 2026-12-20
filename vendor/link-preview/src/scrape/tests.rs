use std::cell::RefCell;
use std::future::Future;

use serde_json::{Value, json};
use url::Url;

use super::{Fetch, FetchError, Response, ScrapeError, ScrapeOptions, scrape};

struct Route {
    prefix: &'static str,
    accept: Option<&'static str>,
    headers: Vec<(&'static str, String)>,
    body: String,
    failure: Option<FetchError>,
}

#[derive(Default)]
struct Routes {
    routes: Vec<Route>,
    calls: RefCell<Vec<String>>,
}

impl Routes {
    fn serve(mut self, prefix: &'static str, content_type: &str, body: &str) -> Self {
        self.routes.push(Route {
            prefix,
            accept: None,
            headers: vec![("content-type", content_type.to_owned())],
            body: body.to_owned(),
            failure: None,
        });
        self
    }

    fn html(self, prefix: &'static str, body: &str) -> Self {
        self.serve(prefix, "text/html; charset=utf-8", body)
    }

    fn json(self, prefix: &'static str, body: &Value) -> Self {
        self.serve(prefix, "application/json", &body.to_string())
    }

    fn fail(mut self, prefix: &'static str, error: FetchError) -> Self {
        self.routes.push(Route {
            prefix,
            accept: None,
            headers: Vec::new(),
            body: String::new(),
            failure: Some(error),
        });
        self
    }

    fn for_accept(mut self, accept: &'static str) -> Self {
        if let Some(route) = self.routes.last_mut() {
            route.accept = Some(accept);
        }
        self
    }

    fn with_header(mut self, name: &'static str, value: &str) -> Self {
        if let Some(route) = self.routes.last_mut() {
            route.headers.push((name, value.to_owned()));
        }
        self
    }
}

struct Answer {
    url: Url,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
}

impl Fetch for Routes {
    type Response = Answer;

    fn get(
        &self,
        url: &Url,
        accept: &'static str,
    ) -> impl Future<Output = Result<Answer, FetchError>> {
        self.calls.borrow_mut().push(url.to_string());
        let route = self.routes.iter().find(|route| {
            url.as_str().starts_with(route.prefix) && route.accept.is_none_or(|only| only == accept)
        });
        let answer = match route.and_then(|route| route.failure) {
            Some(error) => Err(error),
            None => route
                .map(|route| Answer {
                    url: url.clone(),
                    headers: route.headers.clone(),
                    body: route.body.clone().into_bytes(),
                })
                .ok_or(FetchError::Status(404)),
        };
        std::future::ready(answer)
    }
}

impl Response for Answer {
    fn url(&self) -> Url {
        self.url.clone()
    }

    fn header(&self, name: &str) -> Option<String> {
        self.headers
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.clone())
    }

    fn body(self, limit: usize) -> impl Future<Output = Option<Vec<u8>>> {
        std::future::ready(Some(self.body.into_iter().take(limit).collect()))
    }
}

fn options() -> ScrapeOptions {
    ScrapeOptions {
        klipy_api_key: Some("key".to_owned()),
    }
}

async fn preview(routes: &Routes, target: &str) -> Option<Value> {
    let url = Url::parse(target).ok()?;
    let preview = scrape(routes, &url, &options()).await.ok()?;
    Some(Value::Object(
        preview.to_matrix(|url| format!("mxc://s/{url}")),
    ))
}

#[tokio::test]
async fn reads_open_graph_tags_and_resolves_the_image() {
    let routes = Routes::default().html(
        "https://news.example/post",
        r#"<html><head>
            <meta property="og:title" content="A post">
            <meta property="og:description" content="Something happened">
            <meta property="og:site_name" content="Example">
            <meta property="og:image" content="/cover.png">
            <meta property="og:image:width" content="640">
            <meta property="og:image:height" content="nope">
        </head></html>"#,
    );
    assert_eq!(
        preview(&routes, "https://news.example/post").await,
        Some(json!({
            "og:title": "A post",
            "og:description": "Something happened",
            "og:site_name": "Example",
            "og:image": "mxc://s/https://news.example/cover.png",
            "og:image:width": 640,
        }))
    );
}

#[tokio::test]
async fn falls_back_to_title_twitter_tags_and_decodes_entities() {
    let routes = Routes::default()
        .html(
            "https://plain.example/",
            r#"<title> Plain &amp; page </title><meta name="description" content="No og here">"#,
        )
        .html(
            "https://cartoons.example/",
            r#"<meta name="twitter:title" content="Tom &amp; Jerry">
            <meta name="twitter:description" content="Cat &#x26; mouse">
            <meta name="twitter:image" content="https://cdn.example/card.png?a=1&amp;b=2">"#,
        );
    assert_eq!(
        preview(&routes, "https://plain.example/").await,
        Some(json!({ "og:title": "Plain & page", "og:description": "No og here" }))
    );
    assert_eq!(
        preview(&routes, "https://cartoons.example/").await,
        Some(json!({
            "og:title": "Tom & Jerry",
            "og:description": "Cat & mouse",
            "og:image": "mxc://s/https://cdn.example/card.png?a=1&b=2",
        }))
    );
}

#[tokio::test]
async fn refuses_private_urls_and_never_fetches_them() {
    let routes = Routes::default().html(
        "https://news.example/",
        r#"<meta property="og:title" content="t"><meta property="og:image" content="http://127.0.0.1/x.png">"#,
    );
    for target in ["http://localhost/", "http://10.0.0.1/", "http://[::1]/"] {
        assert_eq!(preview(&routes, target).await, None);
    }
    assert!(routes.calls.borrow().is_empty());
    assert_eq!(
        preview(&routes, "https://news.example/").await,
        Some(json!({ "og:title": "t" }))
    );
}

#[tokio::test]
async fn previews_direct_media_and_caps_videos() {
    let routes = Routes::default()
        .serve("https://cdn.example/clip.gif", "image/gif", "")
        .serve("https://cdn.example/clip.mp4", "video/mp4", "")
        .serve("https://cdn.example/big.mp4", "video/mp4", "")
        .with_header("content-length", &(101 * 1024 * 1024).to_string())
        .serve("https://api.example/", "application/json", "{}");
    assert_eq!(
        preview(&routes, "https://cdn.example/clip.gif").await,
        Some(json!({
            "og:image": "mxc://s/https://cdn.example/clip.gif",
            "og:image:type": "image/gif",
        }))
    );
    assert_eq!(
        preview(&routes, "https://cdn.example/clip.mp4").await,
        Some(json!({
            "og:video": "mxc://s/https://cdn.example/clip.mp4",
            "og:video:type": "video/mp4",
        }))
    );
    assert_eq!(preview(&routes, "https://cdn.example/big.mp4").await, None);
    assert_eq!(preview(&routes, "https://api.example/").await, None);
}

#[tokio::test]
async fn lists_images_once_and_keeps_presentation_hints() {
    let routes = Routes::default().html(
        "https://gallery.example/post",
        r##"<meta property="og:title" content="Gallery">
        <meta name="theme-color" content="#ff4500">
        <meta name="twitter:card" content="player">
        <meta property="og:image" content="/1.png"><meta property="og:image:width" content="100"><meta property="og:image:height" content="50">
        <meta property="og:image" content="https://cdn.example/2.png">
        <meta property="og:image" content="https://cdn.example/2.png">
        <meta property="og:image:secure_url" content="https://cdn.example/ignored.png">
        <meta property="og:image" content="http://10.0.0.1/private.png">"##,
    );
    let first = "mxc://s/https://gallery.example/1.png";
    assert_eq!(
        preview(&routes, "https://gallery.example/post").await,
        Some(json!({
            "og:title": "Gallery",
            "com.sable.theme_color": "#ff4500",
            "og:image": first,
            "og:image:width": 100,
            "og:image:height": 50,
            "com.sable.images": [
                { "url": first, "width": 100, "height": 50 },
                { "url": "mxc://s/https://cdn.example/2.png" },
            ],
        }))
    );
}

#[tokio::test]
async fn marks_a_video_shown_with_a_gif_as_a_gif() {
    let page = r#"<meta property="og:title" content="Sigh">
        <meta property="og:image" content="https://media.tenor.com/a/sigh.gif">
        <meta property="og:video" content="https://media.tenor.com/a/sigh.mp4">
        <meta property="og:video:type" content="video/mp4">"#;
    let routes = Routes::default()
        .html("https://tenor.com/view/sigh-gif-1", page)
        .html(
            "https://video.example/sigh",
            r#"<meta property="og:image" content="https://video.example/poster.jpg">
            <meta property="og:video" content="https://video.example/sigh.mp4">"#,
        );
    assert_eq!(
        preview(&routes, "https://tenor.com/view/sigh-gif-1").await,
        Some(json!({
            "og:title": "Sigh",
            "og:image": "mxc://s/https://media.tenor.com/a/sigh.gif",
            "og:video": "mxc://s/https://media.tenor.com/a/sigh.mp4",
            "og:video:type": "video/mp4",
            "og:video:com.sable.gif": true,
        }))
    );
    let elsewhere = preview(&routes, "https://video.example/sigh").await;
    assert_eq!(
        elsewhere
            .as_ref()
            .and_then(|preview| preview.get("og:video:com.sable.gif")),
        None
    );
}

#[tokio::test]
async fn proxies_the_declared_video_but_not_an_embed_player() {
    let routes = Routes::default()
        .html(
            "https://site.example/watch",
            r#"<meta property="og:title" content="Clip">
            <meta property="og:video" content="http://cdn.example/clip.mp4">
            <meta property="og:video:secure_url" content="https://cdn.example/clip.mp4">
            <meta property="og:video:width" content="1280">"#,
        )
        .html(
            "https://site.example/embed",
            r#"<meta property="og:title" content="Watch">
            <meta property="og:video" content="https://site.example/embed/1">
            <meta property="og:video:type" content="text/html">"#,
        );
    assert_eq!(
        preview(&routes, "https://site.example/watch").await,
        Some(json!({
            "og:title": "Clip",
            "og:video": "mxc://s/https://cdn.example/clip.mp4",
            "og:video:type": "video/mp4",
            "og:video:width": 1280,
        }))
    );
    assert_eq!(
        preview(&routes, "https://site.example/embed").await,
        Some(json!({ "og:title": "Watch" }))
    );
}

#[tokio::test]
async fn takes_titles_from_oembed() {
    let routes = Routes::default()
        .html(
            "https://www.reddit.com/r/pics/comments/92dd8/",
            r#"<meta property="og:title" content="From the pics community on Reddit"><meta property="og:description" content="Explore this post">"#,
        )
        .json(
            "https://www.reddit.com/oembed?format=json&url=https%3A%2F%2Fwww.reddit.com%2Fr%2Fpics%2Fcomments%2F92dd8%2F",
            &json!({ "title": "test post please ignore", "provider_name": "reddit" }),
        )
        .json(
            "https://www.tiktok.com/oembed",
            &json!({ "title": "caption", "author_name": "Scout", "provider_name": "TikTok" }),
        )
        .html(
            "https://site.example/post",
            r#"<meta property="og:title" content="Post"><link rel="alternate" type="application/json+oembed" href="/oembed?id=1">"#,
        )
        .json(
            "https://site.example/oembed?id=1",
            &json!({ "title": "ignored", "provider_name": "Site", "thumbnail_url": "https://cdn.example/t.jpg", "thumbnail_width": 320 }),
        );
    assert_eq!(
        preview(&routes, "https://www.reddit.com/r/pics/comments/92dd8/").await,
        Some(json!({
            "og:title": "From the pics community on Reddit",
            "og:description": "test post please ignore",
            "og:site_name": "reddit",
            "og:type": "note",
            "note:content": "test post please ignore",
        }))
    );
    assert_eq!(
        preview(&routes, "https://www.tiktok.com/@scout/video/1").await,
        Some(json!({
            "og:title": "caption",
            "og:description": "caption",
            "og:site_name": "TikTok",
            "com.sable.author_name": "Scout",
            "og:type": "note",
            "note:author": "Scout",
            "note:content": "caption",
        }))
    );
    assert_eq!(
        preview(&routes, "https://site.example/post").await,
        Some(json!({
            "og:title": "Post",
            "og:site_name": "Site",
            "og:image": "mxc://s/https://cdn.example/t.jpg",
            "og:image:width": 320,
        }))
    );
}

#[tokio::test]
async fn reads_youtube_videos_from_oembed_and_never_the_page() {
    let routes = Routes::default()
        .json(
            "https://www.youtube.com/oembed?format=json&url=https%3A%2F%2Fyoutu.be%2Fabc",
            &json!({
                "title": "Video",
                "author_name": "Channel",
                "provider_name": "YouTube",
                "thumbnail_url": "https://i.ytimg.com/vi/abc/hqdefault.jpg",
                "thumbnail_width": 480,
                "thumbnail_height": 360,
            }),
        )
        .html(
            "https://www.youtube.com/@channel",
            r#"<meta property="og:title" content="Channel">"#,
        );
    assert_eq!(
        preview(&routes, "https://youtu.be/abc").await,
        Some(json!({
            "og:title": "Video",
            "og:site_name": "YouTube",
            "com.sable.author_name": "Channel",
            "og:image": "mxc://s/https://i.ytimg.com/vi/abc/hqdefault.jpg",
            "og:image:width": 480,
            "og:image:height": 360,
        }))
    );
    assert!(
        !routes
            .calls
            .borrow()
            .iter()
            .any(|call| call.starts_with("https://youtu.be"))
    );
    assert_eq!(
        preview(&routes, "https://www.youtube.com/@channel").await,
        Some(json!({ "og:title": "Channel" }))
    );
}

#[tokio::test]
async fn reads_tweets_from_fxtwitter() {
    let author = json!({ "name": "NASA", "screen_name": "NASA", "avatar_url": "https://pbs.twimg.com/avatar.jpg" });
    let routes = Routes::default()
        .json(
            "https://api.fxtwitter.com/status/123",
            &json!({ "tweet": {
                "url": "https://x.com/NASA/status/123", "possibly_sensitive": true,
                "text": "Liftoff", "author": author, "created_timestamp": 1_700_000_000,
                "replies": 1, "retweets": 2, "likes": 3,
                "media": {
                    "photos": [{ "url": "https://pbs.twimg.com/a.jpg", "width": 10, "height": 20, "altText": "rocket" }, { "url": "https://pbs.twimg.com/b.jpg" }],
                    "videos": [{ "url": "https://video.twimg.com/v.mp4", "thumbnail_url": "https://pbs.twimg.com/v.jpg", "type": "gif", "format": "video/mp4" }],
                },
                "quote": { "url": "https://x.com/esa/status/1", "text": "quoted", "author": { "screen_name": "esa" }, "quote": { "text": "deeper" } },
            } }),
        )
        .html(
            "https://x.com/NASA/status/9",
            r#"<meta property="og:title" content="from the page">"#,
        );
    assert_eq!(
        preview(&routes, "https://x.com/NASA/status/123?s=20").await,
        Some(json!({
            "og:site_name": "X",
            "og:title": "NASA (@NASA)",
            "og:description": "Liftoff",
            "og:type": "note",
            "note:author": "NASA",
            "note:author:handle": "NASA",
            "note:author:image": "mxc://s/https://pbs.twimg.com/avatar.jpg",
            "note:author:url": "https://x.com/NASA",
            "note:content": "Liftoff",
            "note:published_time": "2023-11-14T22:13:20.000Z",
            "note:relation": ["like", "boost", "reply", "quoted_note"],
            "note:relation:like": "3",
            "note:relation:boost": "2",
            "note:relation:reply": "1",
            "note:relation:quoted_note": "1",
            "note:sensitivity": "inappropriate",
            "og:image:1": "mxc://s/https://pbs.twimg.com/a.jpg",
            "og:image:1:width": 10,
            "og:image:1:height": 20,
            "og:image:1:alt": "rocket",
            "og:image:2": "mxc://s/https://pbs.twimg.com/b.jpg",
            "og:video:1": "mxc://s/https://video.twimg.com/v.mp4",
            "og:video:1:type": "video/mp4",
            "og:video:1:com.sable.gif": true,
            "og:video:1:com.sable.poster": "mxc://s/https://pbs.twimg.com/v.jpg",
            "related:1:og:type": "note",
            "related:1:og:url": "https://x.com/esa/status/1",
            "related:1:note:author": "esa",
            "related:1:note:author:handle": "esa",
            "related:1:note:author:url": "https://x.com/esa",
            "related:1:note:content": "quoted",
        }))
    );
    assert_eq!(
        preview(&routes, "https://x.com/NASA/status/9").await,
        Some(json!({ "og:title": "from the page" }))
    );
}

#[tokio::test]
async fn a_tweet_is_not_read_from_its_page_while_fxtwitter_fails() {
    let page = r#"<meta property="og:title" content="from the page">"#;
    let routes = Routes::default()
        .fail("https://api.fxtwitter.com/", FetchError::Timeout)
        .html("https://x.com/", page)
        .html("https://fixupx.com/", page);
    for target in [
        "https://x.com/NASA/status/1",
        "https://fixupx.com/NASA/status/1",
    ] {
        let error = match Url::parse(target) {
            Ok(url) => scrape(&routes, &url, &options()).await.err(),
            Err(_) => None,
        };
        assert_eq!(error, Some(ScrapeError::Fetch(FetchError::Timeout)));
    }
}

#[tokio::test]
async fn translates_a_tweet_into_the_language_its_link_ends_with() {
    let author = json!({ "name": "Ran", "screen_name": "ran" });
    let translated = json!({
        "text": "こんにちは", "author": author,
        "translation": { "text": "Hello", "source_lang": "ja", "target_lang": "en" },
    });
    let routes = Routes::default()
        .json(
            "https://api.fxtwitter.com/status/123/en",
            &json!({ "tweet": translated }),
        )
        .json(
            "https://api.fxtwitter.com/status/123",
            &json!({ "tweet": { "text": "こんにちは", "author": author } }),
        );
    let read = |preview: Option<serde_json::Value>| {
        let key = |key: &str| {
            preview
                .as_ref()
                .and_then(|preview| preview.get(key).cloned())
        };
        (key("note:content"), key("note:content:translated_from"))
    };
    let translated = (Some(json!("Hello")), Some(json!("ja")));
    let original = (Some(json!("こんにちは")), None);

    assert_eq!(
        read(preview(&routes, "https://fxtwitter.com/ran/status/123/en").await),
        translated
    );
    assert_eq!(
        read(preview(&routes, "https://x.com/ran/status/123/en?s=20").await),
        translated
    );
    assert_eq!(
        read(preview(&routes, "https://x.com/ran/status/123").await),
        original
    );
    assert_eq!(
        read(preview(&routes, "https://x.com/ran/status/123/photo/1").await),
        original
    );
}

#[tokio::test]
async fn reads_fediverse_notes_from_their_activitypub_object() {
    let mastodon = r#"<meta property="og:title" content="Ann (@ann@social.example)"><meta property="og:image" content="https://social.example/avatar.png"><link rel="alternate" type="application/activity+json" href="https://social.example/users/ann/statuses/1">"#;
    let misskey = r#"<meta name="misskey:note-id" content="n1"><meta property="og:title" content="Bo (@bo)">"#;
    let routes = Routes::default()
        .json(
            "https://social.example/users/ann/statuses/1",
            &json!({
                "type": "Note",
                "id": "https://social.example/users/ann/statuses/1",
                "url": "https://social.example/@ann/1",
                "attributedTo": "https://social.example/users/ann",
                "content": "<p>first &amp; <span>second</span></p><p>line<br>break</p>",
                "published": "2026-10-12T00:00:00Z",
                "sensitive": true,
                "summary": "food",
                "attachment": [
                    { "type": "Document", "mediaType": "image/webp", "url": "https://files.example/a.webp", "name": "soup", "width": 800, "height": 600 },
                    { "type": "Document", "mediaType": "audio/mpeg", "url": "https://files.example/a.mp3" },
                    { "type": "Document", "mediaType": "video/mp4", "url": "https://files.example/a.mp4", "icon": { "type": "Image", "url": "/thumbs/a.png" } },
                ],
                "replies": { "totalItems": 2 },
                "likes": { "totalItems": 5 },
                "quoteUri": "https://misskey.example/notes/n1",
            }),
        )
        .for_accept("application/activity+json")
        .json(
            "https://social.example/users/ann",
            &json!({ "preferredUsername": "ann", "name": "Ann", "icon": { "url": "https://social.example/avatar.png" }, "url": "https://social.example/@ann" }),
        )
        .for_accept("application/activity+json")
        .json(
            "https://misskey.example/notes/n1",
            &json!({ "type": "Note", "content": "quoted", "attachment": [{ "type": "Image", "url": "/files/b.png" }] }),
        )
        .for_accept("application/activity+json")
        .html("https://social.example/@ann/1", mastodon)
        .html("https://misskey.example/notes/n1", misskey);
    assert_eq!(
        preview(&routes, "https://social.example/@ann/1").await,
        Some(json!({
            "og:title": "Ann (@ann@social.example)",
            "og:description": "first & second\n\nline\nbreak",
            "og:type": "note",
            "note:author": "Ann",
            "note:author:handle": "ann@social.example",
            "note:author:image": "mxc://s/https://social.example/avatar.png",
            "note:author:url": "https://social.example/@ann",
            "note:content": "first & second\n\nline\nbreak",
            "note:published_time": "2026-10-12T00:00:00.000Z",
            "note:relation": ["like", "reply", "quoted_note"],
            "note:relation:like": "5",
            "note:relation:reply": "2",
            "note:relation:quoted_note": "1",
            "note:sensitivity": "inappropriate",
            "note:sensitivity:reason": "food",
            "og:image:1": "mxc://s/https://files.example/a.webp",
            "og:image:1:type": "image/webp",
            "og:image:1:width": 800,
            "og:image:1:height": 600,
            "og:image:1:alt": "soup",
            "og:video:1": "mxc://s/https://files.example/a.mp4",
            "og:video:1:type": "video/mp4",
            "og:video:1:com.sable.poster": "mxc://s/https://social.example/thumbs/a.png",
            "related:1:og:type": "note",
            "related:1:og:url": "https://misskey.example/notes/n1",
            "related:1:note:content": "quoted",
            "related:1:og:image": "mxc://s/https://misskey.example/files/b.png",
        }))
    );
    assert_eq!(
        preview(&routes, "https://misskey.example/notes/n1").await,
        Some(json!({
            "og:title": "Bo (@bo)",
            "og:description": "quoted",
            "og:type": "note",
            "note:content": "quoted",
            "og:image": "mxc://s/https://misskey.example/files/b.png",
        }))
    );
}

#[tokio::test]
async fn reads_note_tags_from_a_page() {
    let routes = Routes::default().html(
        "https://wafrn.example/post/1",
        r#"<head prefix="note: https://sable.moe/ns/note#">
            <meta property="og:type" content="note">
            <meta property="og:site_name" content="wafrn">
            <meta property="note:author" content="Josie">
            <meta property="note:author:url" content="/blog/josie">
            <meta property="note:content" content="i can't believe it">
            <meta property="note:relation" content="like">
            <meta property="note:relation:like" content="2">
            <meta property="note:relation" content="quoted_note">
            <meta property="note:relation:quoted_note" content="q">
            <meta property="note:sensitivity" content="spoiler">
            <meta property="note:sensitivity:reason" content="Star Wars">
            <meta property="og:image" content="/a.png">
            <meta property="og:image:width" content="4">
            <meta property="og:image" content="http://10.0.0.1/b.png">
            <meta property="og:image" content="/c.png">
            <meta property="og:image:alt" content="c">
            <meta property="related:q:og:type" content="note">
            <meta property="related:q:note:content" content="quoted">
            <meta property="related:q:og:image" content="/d.png">"#,
    );
    assert_eq!(
        preview(&routes, "https://wafrn.example/post/1").await,
        Some(json!({
            "og:type": "note",
            "og:site_name": "wafrn",
            "og:description": "i can't believe it",
            "note:author": "Josie",
            "note:author:url": "https://wafrn.example/blog/josie",
            "note:content": "i can't believe it",
            "note:relation": ["like", "quoted_note"],
            "note:relation:like": "2",
            "note:relation:quoted_note": "1",
            "note:sensitivity": "spoiler",
            "note:sensitivity:reason": "Star Wars",
            "og:image:1": "mxc://s/https://wafrn.example/a.png",
            "og:image:1:width": 4,
            "og:image:2": "mxc://s/https://wafrn.example/c.png",
            "og:image:2:alt": "c",
            "related:1:og:type": "note",
            "related:1:note:content": "quoted",
            "related:1:og:image": "mxc://s/https://wafrn.example/d.png",
        }))
    );
}

#[tokio::test]
async fn uses_the_fxtumblr_render_for_a_post_without_an_image() {
    let render = "https://tpmblr.com/_api/renders/post/staff/42/render.png";
    let routes = Routes::default()
        .html(
            "https://www.tumblr.com/staff/42",
            r#"<meta property="og:title" content="Reblog by @staff"><meta property="og:description" content="text">"#,
        )
        .html(
            "https://tpmblr.com/staff/42",
            &format!(r#"<meta property="og:title" content="staff"><meta property="og:image" content="{render}">"#),
        );
    assert_eq!(
        preview(&routes, "https://www.tumblr.com/staff/42/some-slug").await,
        Some(json!({
            "og:title": "Reblog by @staff",
            "og:description": "text",
            "og:site_name": "Tumblr",
            "og:type": "note",
            "note:author": "staff",
            "note:author:handle": "staff",
            "note:author:url": "https://staff.tumblr.com",
            "note:content": "text",
            "og:image": format!("mxc://s/{render}"),
        }))
    );
    assert_eq!(
        preview(&routes, "https://tumblr.com/staff/42")
            .await
            .and_then(|preview| preview.get("og:image").cloned()),
        Some(json!(format!("mxc://s/{render}")))
    );
}

#[tokio::test]
async fn reads_bluesky_posts_from_their_pds() {
    let blob = |cid: &str, mime: &str| json!({ "$type": "blob", "ref": { "$link": cid }, "mimeType": mime, "size": 1 });
    let routes = Routes::default()
        .json(
            "https://slingshot.microcosm.blue/xrpc/com.bad-example.identity.resolveMiniDoc?identifier=alice.test",
            &json!({ "did": "did:plc:alice", "handle": "alice.test", "pds": "https://pds.example" }),
        )
        .json(
            "https://slingshot.microcosm.blue/xrpc/com.bad-example.identity.resolveMiniDoc?identifier=did%3Aplc%3Abob",
            &json!({ "did": "did:plc:bob", "handle": "bob.test", "pds": "https://pds.example" }),
        )
        .json(
            "https://pds.example/xrpc/com.atproto.repo.getRecord?repo=did%3Aplc%3Aalice&collection=app.bsky.feed.post&rkey=3abc",
            &json!({ "value": {
                "text": "hello", "createdAt": "2026-10-12T00:00:00.000Z",
                "labels": { "$type": "com.atproto.label.defs#selfLabels", "values": [{ "val": "graphic-media" }] },
                "embed": {
                    "$type": "app.bsky.embed.recordWithMedia",
                    "media": { "$type": "app.bsky.embed.images", "images": [
                        { "alt": "a cat", "image": blob("bafycat", "image/png"), "aspectRatio": { "width": 4, "height": 3 } },
                    ] },
                    "record": { "record": { "uri": "at://did:plc:bob/app.bsky.feed.post/3def" } },
                },
            } }),
        )
        .json(
            "https://pds.example/xrpc/com.atproto.repo.getRecord?repo=did%3Aplc%3Aalice&collection=app.bsky.actor.profile",
            &json!({ "value": { "displayName": "Alice", "avatar": blob("bafyface", "image/jpeg") } }),
        )
        .json(
            "https://pds.example/xrpc/com.atproto.repo.getRecord?repo=did%3Aplc%3Abob&collection=app.bsky.feed.post&rkey=3def",
            &json!({ "value": {
                "text": "quoted",
                "embed": { "$type": "app.bsky.embed.video", "presentation": "gif", "video": blob("bafyclip", "video/mp4") },
            } }),
        )
        .json(
            "https://constellation.microcosm.blue/links/all",
            &json!({ "links": {
                "app.bsky.feed.like": { ".subject.uri": { "records": 9, "distinct_dids": 7 } },
                "app.bsky.feed.post": { ".reply.root.uri": { "records": 3, "distinct_dids": 2 } },
            } }),
        );
    let blob_url = |did: &str, cid: &str| {
        format!(
            "mxc://s/https://pds.example/xrpc/com.atproto.sync.getBlob?did=did%3Aplc%3A{did}&cid={cid}"
        )
    };
    let cdn = |preset: &str, did: &str, cid: &str| {
        format!("mxc://s/https://cdn.bsky.app/img/{preset}/plain/did:plc:{did}/{cid}@webp")
    };
    assert_eq!(
        preview(&routes, "https://bsky.app/profile/alice.test/post/3abc").await,
        Some(json!({
            "og:site_name": "Bluesky",
            "og:title": "Alice (@alice.test)",
            "og:description": "hello",
            "og:type": "note",
            "note:author": "Alice",
            "note:author:handle": "alice.test",
            "note:author:image": cdn("avatar_thumbnail", "alice", "bafyface"),
            "note:author:url": "https://bsky.app/profile/alice.test",
            "note:content": "hello",
            "note:published_time": "2026-10-12T00:00:00.000Z",
            "note:relation": ["like", "reply", "quoted_note"],
            "note:relation:like": "7",
            "note:relation:reply": "3",
            "note:relation:quoted_note": "1",
            "note:sensitivity": "graphic",
            "og:image:1": cdn("feed_fullsize", "alice", "bafycat"),
            "og:image:1:type": "image/webp",
            "og:image:1:width": 4,
            "og:image:1:height": 3,
            "og:image:1:alt": "a cat",
            "related:1:og:type": "note",
            "related:1:og:url": "https://bsky.app/profile/bob.test/post/3def",
            "related:1:note:author": "bob.test",
            "related:1:note:author:handle": "bob.test",
            "related:1:note:author:url": "https://bsky.app/profile/bob.test",
            "related:1:note:content": "quoted",
            "related:1:og:video": blob_url("bob", "bafyclip"),
            "related:1:og:video:type": "video/mp4",
            "related:1:og:video:com.sable.gif": true,
            "related:1:og:video:com.sable.poster": "mxc://s/https://video.bsky.app/watch/did:plc:bob/bafyclip/thumbnail.jpg",
        }))
    );
}

#[tokio::test]
async fn falls_back_to_the_page_for_an_unresolvable_bluesky_post() {
    let routes = Routes::default().html(
        "https://bsky.app/profile/gone.test/post/1",
        r#"<meta property="og:title" content="Post by gone.test">"#,
    );
    assert_eq!(
        preview(&routes, "https://bsky.app/profile/gone.test/post/1").await,
        Some(json!({ "og:title": "Post by gone.test" }))
    );
}

#[test]
fn decodes_known_entities_and_leaves_the_rest() {
    assert_eq!(
        super::html::decode_entities("a &amp; b &#x26; &#38; &nbsp; &NBSP; &bogus; &#0; &amp"),
        "a & b & & \u{a0} &NBSP; &bogus; &#0; &amp"
    );
}

#[tokio::test]
async fn reads_klipy_items_from_the_api_and_never_the_page() {
    let gif = |size: &str, width: u64| json!({ "gif": { "url": format!("https://static.klipy.com/ii/a/{size}.gif"), "width": width, "height": width, "size": 1000 } });
    let routes = Routes::default()
        .html("https://klipy.com/", "<title>Just a moment...</title>")
        .json(
            "https://api.klipy.com/api/v1/key/gifs/items?slugs=greetings-PSr",
            &json!({ "result": true, "data": { "data": [{
                "slug": "greetings-PSr",
                "title": "Greetings",
                "file": { "hd": gif("hd", 498), "md": gif("md", 640), "sm": gif("sm", 220) },
            }] } }),
        )
        .json(
            "https://api.klipy.com/api/v1/key/clips/items?slugs=cat-2331",
            &json!({ "result": true, "data": { "data": [{
                "slug": "cat-2331",
                "title": "Cat",
                "file": { "mp4": "https://static.klipy.com/ii/b/clip.mp4" },
                "file_meta": { "mp4": { "width": 576, "height": 1024 } },
            }] } }),
        );

    assert_eq!(
        preview(&routes, "https://klipy.com/gifs/greetings-PSr").await,
        Some(json!({
            "og:site_name": "Klipy",
            "og:title": "Greetings",
            "og:image": "mxc://s/https://static.klipy.com/ii/a/md.gif",
            "og:image:width": 640,
            "og:image:height": 640,
        }))
    );
    assert_eq!(
        preview(&routes, "https://klipy.com/clips/cat-2331").await,
        Some(json!({
            "og:site_name": "Klipy",
            "og:title": "Cat",
            "og:video": "mxc://s/https://static.klipy.com/ii/b/clip.mp4",
            "og:video:type": "video/mp4",
            "og:video:width": 576,
            "og:video:height": 1024,
        }))
    );
    assert_eq!(
        preview(&routes, "https://klipy.com/gifs/missing").await,
        None
    );

    let url = Url::parse("https://klipy.com/gifs/greetings-PSr").ok();
    let unkeyed = match url {
        Some(url) => scrape(&routes, &url, &ScrapeOptions::default()).await.ok(),
        None => None,
    };
    assert!(unkeyed.is_none());
    assert!(
        routes
            .calls
            .borrow()
            .iter()
            .all(|call| call.starts_with("https://api.klipy.com/"))
    );
}

fn parse(link: &str) -> Option<Url> {
    let url = Url::parse(link).ok();
    assert!(url.is_some(), "{link}");
    url
}

#[test]
fn reads_bluesky_post_links() {
    let cases = [
        (
            "https://bsky.app/profile/a.bsky.social/post/3abc",
            Some(("a.bsky.social", "3abc")),
        ),
        (
            "https://bsky.app/profile/a.bsky.social/post/3abc/extra",
            Some(("a.bsky.social", "3abc")),
        ),
        (
            "https://witchsky.app/profile/did:plc:x/post/k",
            Some(("did:plc:x", "k")),
        ),
        ("https://bsky.app/profile//post/3abc", None),
        ("https://bsky.app/profile/a/post/", None),
        ("https://bsky.app/profile/a/post", None),
        ("https://bsky.app/profile/a/feed/x", None),
        ("https://example.com/profile/a/post/k", None),
    ];
    for (link, expected) in cases {
        assert_eq!(
            parse(link).as_ref().and_then(super::bluesky::post_link),
            expected,
            "{link}"
        );
    }
}

#[test]
fn reads_bluesky_at_uris() {
    let cases = [
        (
            "at://did:plc:x/app.bsky.feed.post/k",
            Some(("did:plc:x", "k")),
        ),
        (
            "at://did:plc:x/app.bsky.feed.post/k/x",
            Some(("did:plc:x", "k")),
        ),
        ("at://did/app.bsky.feed.like/k", None),
        ("at:///app.bsky.feed.post/k", None),
        ("at://d/app.bsky.feed.post/", None),
        ("at://d/app.bsky.feed.post", None),
        ("https://d/app.bsky.feed.post/k", None),
    ];
    for (uri, expected) in cases {
        assert_eq!(super::bluesky::at_uri(uri), expected, "{uri}");
    }
}

#[test]
fn reads_klipy_item_links() {
    let cases = [
        (
            "https://klipy.com/gifs/cat-dance_1",
            Some(("gifs", "cat-dance_1")),
        ),
        (
            "https://klipy.com/gifs/cat-dance_1/",
            Some(("gifs", "cat-dance_1")),
        ),
        (
            "https://www.klipy.com//stickers//abc",
            Some(("stickers", "abc")),
        ),
        ("https://klipy.com/clips/abc", Some(("clips", "abc"))),
        ("https://klipy.com/gifs/cat/extra", None),
        ("https://klipy.com/memes/cat", None),
        ("https://klipy.com/gifs/c@t", None),
        ("https://klipy.com/gifs", None),
        ("https://example.com/gifs/cat", None),
    ];
    for (link, expected) in cases {
        assert_eq!(
            parse(link).as_ref().and_then(super::klipy::item_link),
            expected,
            "{link}"
        );
    }
}

#[test]
fn reads_tweet_ids_and_languages() {
    let cases = [
        ("https://x.com/jack/status/20", Some(("20", None))),
        (
            "https://twitter.com/jack/statuses/20abc/fr",
            Some(("20", Some("fr"))),
        ),
        (
            "https://fxtwitter.com/jack/status/20/en/x",
            Some(("20", Some("en"))),
        ),
        ("https://x.com/jack/status/20/FR", Some(("20", None))),
        ("https://x.com/jack/status/20/fra", Some(("20", None))),
        ("https://x.com/i/web/status/20/de", Some(("20", Some("de")))),
        ("https://x.com/i/web/statuses/20", Some(("20", None))),
        ("https://x.com/i/status/20", Some(("20", None))),
        ("https://x.com/i/web/foo/20", None),
        ("https://x.com//status/20", None),
        ("https://x.com/jack/status/", None),
        ("https://x.com/jack/status/abc", None),
        ("https://x.com/jack/status", None),
        ("https://x.com/jack/photo/20", None),
        ("https://example.com/jack/status/20", None),
    ];
    for (link, expected) in cases {
        assert_eq!(
            parse(link).as_ref().and_then(super::twitter::post_id),
            expected,
            "{link}"
        );
    }
}

#[test]
fn keeps_only_leading_digits() {
    let cases = [
        ("123", Some("123")),
        ("123abc", Some("123")),
        ("12.5", Some("12")),
        ("abc", None),
        ("", None),
    ];
    for (value, expected) in cases {
        assert_eq!(super::leading_digits(value), expected, "{value}");
    }
}

#[tokio::test]
async fn a_missing_preview_says_why() {
    let routes = Routes::default()
        .serve("https://files.example/data.zip", "application/zip", "")
        .serve("https://files.example/huge.mp4", "video/mp4", "")
        .with_header("content-length", "999999999999");
    let reason = |target: &str| {
        let url = Url::parse(target).ok();
        let routes = &routes;
        async move {
            match url {
                Some(url) => scrape(routes, &url, &ScrapeOptions::default()).await.err(),
                None => None,
            }
        }
    };
    assert_eq!(
        reason("https://gone.example/").await,
        Some(ScrapeError::Fetch(FetchError::Status(404)))
    );
    assert_eq!(
        reason("https://gone.example/")
            .await
            .map(|error| error.to_string()),
        Some("status 404".to_owned())
    );
    assert_eq!(
        reason("https://files.example/data.zip").await,
        Some(ScrapeError::Unsupported)
    );
    assert_eq!(
        reason("https://files.example/huge.mp4").await,
        Some(ScrapeError::TooLarge)
    );
    assert_eq!(
        reason("http://10.0.0.1/").await,
        Some(ScrapeError::NotPublic)
    );
    assert_eq!(
        reason("https://klipy.com/gifs/greetings-PSr").await,
        Some(ScrapeError::NoKey)
    );
}
