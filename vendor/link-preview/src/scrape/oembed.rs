use serde_json::Value;
use url::Url;

use super::{
    Image, Preview, add_images, image_media, json_size, public_media, public_text, set_tag, text,
    to_image,
};
use crate::note::{Post, PostAuthor};

fn on(url: &Url, domain: &str) -> bool {
    url.host_str().is_some_and(|host| {
        host == domain
            || host
                .strip_suffix(domain)
                .is_some_and(|sub| sub.ends_with('.'))
    })
}

pub(super) fn endpoint(url: &Url) -> Option<Url> {
    let endpoint = if on(url, "reddit.com") {
        "https://www.reddit.com/oembed"
    } else if on(url, "tiktok.com") {
        "https://www.tiktok.com/oembed"
    } else {
        return None;
    };
    with_url(endpoint, url)
}

pub(super) fn youtube(url: &Url) -> Option<Url> {
    if on(url, "youtube.com") || on(url, "youtu.be") {
        with_url("https://www.youtube.com/oembed", url)
    } else {
        None
    }
}

fn with_url(endpoint: &str, url: &Url) -> Option<Url> {
    let mut endpoint = Url::parse(endpoint).ok()?;
    endpoint
        .query_pairs_mut()
        .append_pair("format", "json")
        .append_pair("url", url.as_str());
    Some(endpoint)
}

pub(super) fn merge(preview: &mut Preview, oembed: &Value, authoritative: bool) {
    let title = text(oembed, "title");
    let tags = &mut preview.tags;
    if authoritative && let Some(title) = title.filter(|title| !title.is_empty()) {
        tags.insert("og:description".to_owned(), title.to_owned());
    }
    set_tag(
        tags,
        "og:title",
        title.or_else(|| text(oembed, "author_name")),
    );
    set_tag(tags, "com.sable.author_name", text(oembed, "author_name"));
    set_tag(tags, "og:site_name", text(oembed, "provider_name"));
    if preview.images.is_empty() {
        let thumbnail = to_image(
            text(oembed, "thumbnail_url"),
            None,
            json_size(oembed.get("thumbnail_width")),
            json_size(oembed.get("thumbnail_height")),
        );
        add_images(&mut preview.images, [thumbnail]);
    }
}

pub(super) fn post(oembed: &Value, images: &[Image]) -> Option<Post> {
    let name = public_text(text(oembed, "author_name"));
    let title = public_text(text(oembed, "title"));
    if name.is_none() && title.is_none() {
        return None;
    }
    Some(Post {
        author: PostAuthor {
            name,
            url: public_media(text(oembed, "author_url")),
            ..PostAuthor::default()
        },
        text: title,
        media: images.iter().map(image_media).collect(),
        ..Post::default()
    })
}
