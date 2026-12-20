use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use lol_html::html_content::{ContentType, Element};
use lol_html::{HtmlRewriter, Settings, element, text};
use serde_json::{Map, Value};
use url::Url;

use super::{
    Image, Preview, add_images, public_post, set_tag, to_image, to_size, to_video, with_post,
};
use crate::matrix::{is_card, is_theme_color};
use crate::note::{MAX_MEDIA, NOTE, Post, media_key};

pub(super) struct Page {
    pub(super) preview: Preview,
    pub(super) oembed: Option<String>,
    pub(super) activity: Option<String>,
    pub(super) misskey_note: bool,
}

#[derive(Default)]
struct Found {
    url: String,
    width: Option<String>,
    height: Option<String>,
}

#[derive(Default)]
struct Clip {
    url: Option<String>,
    secure: Option<String>,
    mime: Option<String>,
    width: Option<String>,
    height: Option<String>,
}

#[derive(Default)]
struct State {
    tags: BTreeMap<String, String>,
    fallback: BTreeMap<String, String>,
    found: Vec<Found>,
    clip: Clip,
    oembed: Option<String>,
    activity: Option<String>,
    misskey_note: bool,
    title: String,
    notes: Vec<(String, String)>,
}

impl State {
    fn meta(&mut self, key: &str, content: String) {
        if key == "misskey:note-id" {
            self.misskey_note = true;
        }
        if ["og:", "note:", "related:"]
            .iter()
            .any(|namespace| key.starts_with(namespace))
        {
            self.notes.push((key.to_owned(), content.clone()));
        }
        let clip = &mut self.clip;
        match key {
            "og:video" | "og:video:url" => {
                clip.url.get_or_insert(content);
            }
            "og:video:secure_url" => {
                clip.secure.get_or_insert(content);
            }
            "og:video:type" => {
                clip.mime.get_or_insert(content);
            }
            "og:video:width" => {
                clip.width.get_or_insert(content);
            }
            "og:video:height" => {
                clip.height.get_or_insert(content);
            }
            "og:image" | "og:image:url" => self.found.push(Found {
                url: content,
                ..Found::default()
            }),
            "og:image:width" | "og:image:height" => {
                if let Some(last) = self.found.last_mut() {
                    let side = if key == "og:image:width" {
                        &mut last.width
                    } else {
                        &mut last.height
                    };
                    side.get_or_insert(content);
                }
            }
            _ if key.starts_with("og:image") => {}
            _ if key.starts_with("og:") => set_tag(&mut self.tags, key, Some(&content)),
            _ if key.starts_with("twitter:") || key == "description" || key == "theme-color" => {
                set_tag(&mut self.fallback, key, Some(&content));
            }
            _ => {}
        }
    }
}

fn handlers(state: &RefCell<State>) -> Settings<'_, '_> {
    Settings::new()
        .append_element_content_handler(element!("meta", |element| {
            let key = element
                .get_attribute("property")
                .or_else(|| element.get_attribute("name"));
            let content = element
                .get_attribute("content")
                .map(|content| decode_entities(&content).trim().to_owned());
            if let (Some(key), Some(content)) = (key, content)
                && !key.is_empty()
                && !content.is_empty()
            {
                state.borrow_mut().meta(&key, content);
            }
            Ok(())
        }))
        .append_element_content_handler(element!(
            r#"link[rel="alternate"][type="application/json+oembed"]"#,
            |element| {
                first_href(&mut state.borrow_mut().oembed, element);
                Ok(())
            }
        ))
        .append_element_content_handler(element!(
            r#"link[rel="alternate"][type="application/activity+json"]"#,
            |element| {
                first_href(&mut state.borrow_mut().activity, element);
                Ok(())
            }
        ))
        .append_element_content_handler(text!("title", |chunk| {
            state.borrow_mut().title.push_str(chunk.as_str());
            Ok(())
        }))
}

fn first_href(slot: &mut Option<String>, element: &Element) {
    if slot.is_none() {
        *slot = element
            .get_attribute("href")
            .map(|href| decode_entities(&href));
    }
}

pub(super) fn read_page(body: &[u8], base: &Url) -> Page {
    let state = RefCell::new(State::default());
    let settings = handlers(&state);
    let mut rewriter = HtmlRewriter::new(settings, |_: &[u8]| {});
    // A page the parser gives up on still previews with what it read so far.
    let _ = rewriter.write(body).and_then(|()| rewriter.end());

    let State {
        mut tags,
        fallback,
        found,
        clip,
        oembed,
        activity,
        misskey_note,
        title,
        notes,
    } = state.into_inner();
    let fallback_tag = |key: &str| fallback.get(key).map(String::as_str);

    let title = decode_entities(&title);
    set_tag(
        &mut tags,
        "og:title",
        fallback_tag("twitter:title").or(Some(title.trim())),
    );
    set_tag(
        &mut tags,
        "og:description",
        fallback_tag("twitter:description").or_else(|| fallback_tag("description")),
    );
    if let Some(color) = fallback_tag("theme-color").filter(|color| is_theme_color(color)) {
        tags.insert("com.sable.theme_color".to_owned(), color.to_owned());
    }
    if let Some(card) = fallback_tag("twitter:card").filter(|card| is_card(card)) {
        tags.insert("com.sable.card".to_owned(), card.to_owned());
    }

    let mut images: Vec<Image> = Vec::new();
    add_images(
        &mut images,
        found.iter().map(|image| {
            to_image(
                Some(&image.url),
                Some(base),
                to_size(image.width.as_deref()),
                to_size(image.height.as_deref()),
            )
        }),
    );
    if images.is_empty() {
        let card = fallback_tag("twitter:image").or_else(|| fallback_tag("twitter:image:src"));
        add_images(&mut images, [to_image(card, Some(base), None, None)]);
    }
    let video = to_video(
        clip.secure.as_deref().or(clip.url.as_deref()),
        base,
        clip.mime.as_deref(),
        to_size(clip.width.as_deref()),
        to_size(clip.height.as_deref()),
    );
    let post = page_post(&tags, &notes, base);
    let preview = Preview {
        tags,
        images,
        video,
        post: None,
    };
    Page {
        preview: match post {
            Some(post) => with_post(preview, post),
            None => preview,
        },
        oembed,
        activity,
        misskey_note,
    }
}

fn page_post(
    tags: &BTreeMap<String, String>,
    notes: &[(String, String)],
    base: &Url,
) -> Option<Post> {
    if tags.get("og:type").map(String::as_str) != Some(NOTE) {
        return None;
    }
    Post::read(&note_tags(notes)).map(|post| public_post(post, base))
}

/// Lays the page's Open Graph tags out the way [`Post::read`] reads them. A
/// page repeats `og:image` for each image, with the structured properties
/// after the image they describe, and repeats `note:relation`.
fn note_tags(metas: &[(String, String)]) -> Map<String, Value> {
    let mut tags = Map::new();
    let mut counts: HashMap<(&str, &str), usize> = HashMap::new();
    for (key, value) in metas {
        let (prefix, key) = key
            .strip_prefix("related:")
            .and_then(|rest| rest.split_once(':'))
            .map_or(("", key.as_str()), |(_, rest)| {
                key.split_at(key.len() - rest.len())
            });
        if key == "note:relation" {
            let relations = tags
                .entry(format!("{prefix}{key}"))
                .or_insert_with(|| Value::Array(Vec::new()));
            if let Value::Array(relations) = relations {
                relations.push(value.as_str().into());
            }
            continue;
        }
        let media = ["image", "video"].into_iter().find_map(|kind| {
            let rest = key.strip_prefix("og:")?.strip_prefix(kind)?;
            Some((kind, rest))
        });
        let key = match media {
            Some((kind, "" | ":url")) => {
                let count = counts.entry((prefix, kind)).or_default();
                *count += 1;
                if *count > MAX_MEDIA {
                    continue;
                }
                media_key("og", kind, *count - 1, None)
            }
            Some((kind, property)) => {
                let property = property.strip_prefix(':').unwrap_or_default();
                match counts.get(&(prefix, kind)) {
                    Some(count)
                        if matches!(property, "type" | "width" | "height" | "alt")
                            && *count <= MAX_MEDIA =>
                    {
                        media_key("og", kind, count - 1, Some(property))
                    }
                    _ => continue,
                }
            }
            None => key.to_owned(),
        };
        tags.entry(format!("{prefix}{key}"))
            .or_insert_with(|| value.as_str().into());
    }
    tags
}

/// The text of an HTML fragment, with paragraphs and line breaks as newlines.
pub(super) fn html_text(html: &str) -> String {
    let mut out = Vec::new();
    let settings = Settings::new()
        .append_element_content_handler(element!("br", |element| {
            element.replace("\n", ContentType::Text);
            Ok(())
        }))
        .append_element_content_handler(element!("p", |element| {
            element.after("\n\n", ContentType::Text);
            Ok(())
        }))
        .append_element_content_handler(element!("*", |element| {
            element.remove_and_keep_content();
            Ok(())
        }));
    let mut rewriter = HtmlRewriter::new(settings, |chunk: &[u8]| out.extend_from_slice(chunk));
    let _ = rewriter
        .write(html.as_bytes())
        .and_then(|()| rewriter.end());
    decode_entities(String::from_utf8_lossy(&out).trim())
}

/// Attribute values and `<title>` reach the handlers with their entities intact.
pub(super) fn decode_entities(value: &str) -> String {
    html_escape::decode_html_entities(value).into_owned()
}
