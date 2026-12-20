use std::collections::BTreeMap;

use url::Url;

use super::{Fetch, Preview, add_images, fetch_json, json_size, set_tag, text, to_image, to_video};

pub(super) fn item_link(url: &Url) -> Option<(&str, &str)> {
    if !matches!(url.host_str()?, "klipy.com" | "www.klipy.com") {
        return None;
    }
    let segments: Vec<_> = url
        .path_segments()?
        .filter(|segment| !segment.is_empty())
        .collect();
    let is_slug = |slug: &str| {
        slug.bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    };
    match segments[..] {
        [collection @ ("gifs" | "stickers" | "clips"), slug] if is_slug(slug) => {
            Some((collection, slug))
        }
        _ => None,
    }
}

pub(super) async fn preview_item<F: Fetch>(
    fetch: &F,
    collection: &str,
    slug: &str,
    api_key: &str,
) -> Option<Preview> {
    let mut api = Url::parse("https://api.klipy.com/api/v1/").ok()?;
    api.path_segments_mut()
        .ok()?
        .pop_if_empty()
        .extend([api_key, collection, "items"]);
    api.query_pairs_mut().append_pair("slugs", slug);
    let body = fetch_json(fetch, &api, "application/json").await?;
    let item = body
        .pointer("/data/data")?
        .as_array()?
        .iter()
        .find(|item| text(*item, "slug") == Some(slug))?;

    let mut preview = Preview {
        tags: BTreeMap::from([("og:site_name".to_owned(), "Klipy".to_owned())]),
        ..Preview::default()
    };
    set_tag(&mut preview.tags, "og:title", text(item, "title"));
    let file = item.get("file");
    if collection == "clips" {
        let meta = item.pointer("/file_meta/mp4");
        let base = Url::parse("https://klipy.com/").ok()?;
        preview.video = to_video(
            text(file, "mp4"),
            &base,
            Some("video/mp4"),
            json_size(meta.and_then(|meta| meta.get("width"))),
            json_size(meta.and_then(|meta| meta.get("height"))),
        );
    } else {
        let gif = |size: &str| {
            let gif = file?.get(size)?.get("gif");
            to_image(
                text(gif, "url"),
                None,
                json_size(gif.and_then(|gif| gif.get("width"))),
                json_size(gif.and_then(|gif| gif.get("height"))),
            )
        };
        add_images(
            &mut preview.images,
            [gif("md").or_else(|| gif("hd")).or_else(|| gif("sm"))],
        );
    }
    (preview.video.is_some() || !preview.images.is_empty()).then_some(preview)
}

#[cfg(test)]
mod tests {
    use url::Url;

    use super::item_link;

    #[test]
    fn reads_share_links() {
        let link = |raw: &str| Url::parse(raw).ok();
        let gif = link("https://klipy.com/gifs/greetings-PSr");
        let clip = link("https://www.klipy.com/clips/they-love-me-spider-man/");
        assert_eq!(
            gif.as_ref().and_then(item_link),
            Some(("gifs", "greetings-PSr"))
        );
        assert_eq!(
            clip.as_ref().and_then(item_link),
            Some(("clips", "they-love-me-spider-man"))
        );
        for other in [
            "https://klipy.com/",
            "https://klipy.com/gifs",
            "https://klipy.com/gifs/cat/extra",
            "https://klipy.com/gifs/c%2Fat",
            "https://klipy.com/memes/cat",
            "https://static.klipy.com/gifs/cat",
        ] {
            assert_eq!(link(other).as_ref().and_then(item_link), None, "{other}");
        }
    }
}
