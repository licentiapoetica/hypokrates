use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;

use futures_util::future::join;
use mime::Mime;
use serde_json::{Map, Value};
use url::Url;

use crate::note::{Post, PostAuthor, PostMedia, PostMediaKind};
use crate::public_url::parse_public_url;

mod activity;
mod bluesky;
mod html;
#[cfg(feature = "reqwest")]
mod http;
mod klipy;
mod oembed;
#[cfg(test)]
mod tests;
mod tiktok;
mod tumblr;
#[cfg(feature = "tunnel")]
mod tunnel;
mod twitter;

pub use tiktok::{resolve_tiktok_short_link, tiktok_short_link};

#[cfg(feature = "reqwest")]
pub use http::ReqwestFetch;
#[cfg(feature = "tunnel")]
pub use tunnel::{TunnelFetch, TunnelResponse};

pub const MAX_DIRECT_VIDEO_BYTES: u64 = 100 * 1024 * 1024;

const MAX_IMAGES: usize = 10;

const MAX_BODY_BYTES: usize = 4 * 1024 * 1024;

const VIDEO_EXTENSIONS: [&str; 5] = [".mp4", ".webm", ".mov", ".m4v", ".ogv"];

/// Why a fetch failed. Never holds the URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FetchError {
    Timeout,
    Network,
    Status(u16),
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Timeout => f.write_str("timed out"),
            Self::Network => f.write_str("network error"),
            Self::Status(status) => write!(f, "status {status}"),
        }
    }
}

impl std::error::Error for FetchError {}

/// Why a scrape found no preview. Never holds the URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScrapeError {
    NotPublic,
    /// A Klipy link without a Klipy API key.
    NoKey,
    Fetch(FetchError),
    /// The page is not HTML, an image or a video.
    Unsupported,
    TooLarge,
    Empty,
}

impl fmt::Display for ScrapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotPublic => f.write_str("not a public url"),
            Self::NoKey => f.write_str("no klipy api key"),
            Self::Fetch(error) => error.fmt(f),
            Self::Unsupported => f.write_str("unsupported content type"),
            Self::TooLarge => f.write_str("too large"),
            Self::Empty => f.write_str("nothing to preview"),
        }
    }
}

impl std::error::Error for ScrapeError {}

pub trait Fetch {
    type Response: Response;

    /// GETs `url` and follows redirects.
    ///
    /// # Errors
    ///
    /// Unless it answers with a success.
    fn get(
        &self,
        url: &Url,
        accept: &'static str,
    ) -> impl Future<Output = Result<Self::Response, FetchError>>;
}

pub trait Response {
    /// Where the response came from after redirects.
    fn url(&self) -> Url;

    fn header(&self, name: &str) -> Option<String>;

    /// At most `limit` bytes of the body.
    fn body(self, limit: usize) -> impl Future<Output = Option<Vec<u8>>>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub url: Url,
    pub width: Option<u64>,
    pub height: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Video {
    pub url: Url,
    pub mime: String,
    pub width: Option<u64>,
    pub height: Option<u64>,
    pub gif: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Preview {
    pub tags: BTreeMap<String, String>,
    pub images: Vec<Image>,
    pub video: Option<Video>,
    pub post: Option<Post>,
}

impl Preview {
    #[must_use]
    pub fn image(&self) -> Option<&Image> {
        self.images.first()
    }

    pub fn to_matrix(&self, media: impl Fn(&Url) -> String) -> Map<String, Value> {
        let mut preview: Map<String, Value> = self
            .tags
            .iter()
            .map(|(key, value)| (key.clone(), Value::from(value.as_str())))
            .collect();
        let mut insert = |key: &str, value: Option<Value>| {
            if let Some(value) = value {
                preview.insert(key.to_owned(), value);
            }
        };
        if let Some(main) = self.image() {
            insert("og:image", Some(media(&main.url).into()));
            insert("og:image:width", main.width.map(Value::from));
            insert("og:image:height", main.height.map(Value::from));
        }
        if let Some(video) = &self.video {
            insert("og:video", Some(media(&video.url).into()));
            insert("og:video:type", Some(video.mime.as_str().into()));
            insert("og:video:width", video.width.map(Value::from));
            insert("og:video:height", video.height.map(Value::from));
            insert(
                "og:video:com.sable.gif",
                video.gif.then_some(Value::Bool(true)),
            );
        }
        if self.images.len() > 1 {
            let images = self.images.iter().map(|image| {
                let mut entry = Map::new();
                entry.insert("url".to_owned(), media(&image.url).into());
                if let Some(width) = image.width {
                    entry.insert("width".to_owned(), width.into());
                }
                if let Some(height) = image.height {
                    entry.insert("height".to_owned(), height.into());
                }
                Value::Object(entry)
            });
            insert("com.sable.images", Some(images.collect()));
        }
        if let Some(post) = &self.post {
            post.clone()
                .map_media(&mut |raw| Url::parse(raw).ok().map(|url| media(&url)))
                .write(&mut preview);
        }
        preview
    }

    #[must_use]
    pub fn media_urls(&self) -> Vec<(Url, PostMediaKind)> {
        let mut urls: Vec<_> = self
            .image()
            .map(|image| (image.url.clone(), PostMediaKind::Image))
            .into_iter()
            .chain(
                self.video
                    .as_ref()
                    .map(|video| (video.url.clone(), PostMediaKind::Video)),
            )
            .collect();
        if let Some(post) = &self.post {
            urls.extend(
                post.media_urls()
                    .into_iter()
                    .filter_map(|(url, kind)| Some((Url::parse(url).ok()?, kind))),
            );
        }
        urls
    }
}

fn post_preview(post: Post, site: &str) -> Preview {
    let mut tags = BTreeMap::from([("og:site_name".to_owned(), site.to_owned())]);
    let author = &post.author;
    let title = match (author.name.as_deref(), author.handle.as_deref()) {
        (Some(name), Some(handle)) => Some(format!("{name} (@{handle})")),
        (name, handle) => name
            .map(ToOwned::to_owned)
            .or_else(|| handle.map(|handle| format!("@{handle}"))),
    };
    set_tag(&mut tags, "og:title", title.as_deref());
    set_tag(&mut tags, "og:description", post.text.as_deref());
    Preview {
        tags,
        post: Some(post),
        ..Preview::default()
    }
}

fn with_post(mut preview: Preview, post: Post) -> Preview {
    set_tag(&mut preview.tags, "og:description", post.text.as_deref());
    preview.images.clear();
    preview.video = None;
    preview.post = Some(post);
    preview
}

/// Resolves the post's links against `base`, dropping those that are not public.
fn public_post(post: Post, base: &Url) -> Post {
    fn links(post: Post, public: &impl Fn(Option<String>) -> Option<String>) -> Post {
        Post {
            url: public(post.url),
            author: PostAuthor {
                url: public(post.author.url),
                ..post.author
            },
            quote: post.quote.map(|quote| Box::new(links(*quote, public))),
            ..post
        }
    }
    let public = |value: Option<String>| parse_public_url(&value?, Some(base)).map(String::from);
    links(
        post.map_media(&mut |raw| parse_public_url(raw, Some(base)).map(String::from)),
        &public,
    )
}

fn image_media(image: &Image) -> PostMedia {
    PostMedia {
        kind: PostMediaKind::Image,
        url: Some(image.url.to_string()),
        width: image.width,
        height: image.height,
        ..PostMedia::default()
    }
}

#[derive(Debug, Clone, Default)]
pub struct ScrapeOptions {
    pub klipy_api_key: Option<String>,
}

/// # Errors
///
/// When the page has no preview, saying why.
pub async fn scrape<F: Fetch>(
    fetch: &F,
    url: &Url,
    options: &ScrapeOptions,
) -> Result<Preview, ScrapeError> {
    let url = parse_public_url(url.as_str(), None).ok_or(ScrapeError::NotPublic)?;
    if let Some((collection, slug)) = klipy::item_link(&url) {
        let key = options.klipy_api_key.as_deref().ok_or(ScrapeError::NoKey)?;
        return klipy::preview_item(fetch, collection, slug, key)
            .await
            .ok_or(ScrapeError::Empty);
    }
    if let Some((id, language)) = twitter::post_id(&url)
        && let Some(preview) = twitter::preview_post(fetch, id, language)
            .await
            .map_err(ScrapeError::Fetch)?
    {
        return Ok(preview);
    }
    if let Some((repo, key)) = bluesky::post_link(&url)
        && let Some(preview) = bluesky::preview_post(fetch, repo, key).await
    {
        return Ok(preview);
    }
    if let Some(endpoint) = oembed::youtube(&url)
        && let Some(found) = fetch_json(fetch, &endpoint, "application/json").await
    {
        let mut preview = Preview::default();
        oembed::merge(&mut preview, &found, false);
        return Ok(preview);
    }
    let mut preview = match tumblr::post_link(&url) {
        Some((blog, render)) => tumblr::preview_post(fetch, &url, &blog, &render).await,
        None => preview_page(fetch, &url).await,
    }?;
    if let Some(video) = &mut preview.video {
        video.gif = preview
            .images
            .iter()
            .any(|image| image.url.path().to_ascii_lowercase().ends_with(".gif"));
    }
    Ok(preview)
}

fn set_tag(tags: &mut BTreeMap<String, String>, key: &str, value: Option<&str>) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
        tags.entry(key.to_owned())
            .or_insert_with(|| value.to_owned());
    }
}

fn leading_digits(value: &str) -> Option<&str> {
    value
        .split(|char: char| !char.is_ascii_digit())
        .next()
        .filter(|digits| !digits.is_empty())
}

/// Reads a size the way `parseInt` does, keeping it only when positive.
fn to_size(value: Option<&str>) -> Option<u64> {
    let value = value?.trim_start();
    let value = value.strip_prefix('+').unwrap_or(value);
    leading_digits(value)?.parse().ok().filter(|size| *size > 0)
}

fn json_size(value: Option<&Value>) -> Option<u64> {
    match value? {
        Value::Number(number) => number.as_u64().filter(|size| *size > 0),
        Value::String(text) => to_size(Some(text)),
        _ => None,
    }
}

fn text<'a>(value: impl Into<Option<&'a Value>>, key: &str) -> Option<&'a str> {
    value.into()?.get(key)?.as_str()
}

fn items(value: Option<&Value>) -> impl Iterator<Item = &Value> {
    value.and_then(Value::as_array).into_iter().flatten()
}

fn to_image(
    value: Option<&str>,
    base: Option<&Url>,
    width: Option<u64>,
    height: Option<u64>,
) -> Option<Image> {
    let url = parse_public_url(value?, base)?;
    (url.path() != "/").then_some(Image { url, width, height })
}

fn to_video(
    value: Option<&str>,
    base: &Url,
    mime: Option<&str>,
    width: Option<u64>,
    height: Option<u64>,
) -> Option<Video> {
    let url = parse_public_url(value?, Some(base))?;
    if url.path() == "/" {
        return None;
    }
    let mime = mime.and_then(|mime| mime.trim().parse::<Mime>().ok());
    let playable = mime.as_ref().map_or_else(
        || {
            let path = url.path().to_ascii_lowercase();
            VIDEO_EXTENSIONS
                .iter()
                .any(|extension| path.ends_with(extension))
        },
        |mime| mime.type_() == mime::VIDEO,
    );
    playable.then(|| Video {
        url,
        mime: mime.map_or_else(
            || "video/mp4".to_owned(),
            |mime| mime.essence_str().to_owned(),
        ),
        width,
        height,
        gif: false,
    })
}

/// Tumblr serves a GIF and its first frame from different hosts and sizes.
fn image_key(image: &Image) -> String {
    let url = &image.url;
    if url
        .host_str()
        .is_some_and(|host| host.ends_with(".media.tumblr.com"))
    {
        url.path()
            .split('/')
            .skip(1)
            .take(2)
            .collect::<Vec<_>>()
            .join("/")
    } else {
        url.as_str().to_owned()
    }
}

fn add_images(images: &mut Vec<Image>, candidates: impl IntoIterator<Item = Option<Image>>) {
    for image in candidates.into_iter().flatten() {
        if images.len() < MAX_IMAGES
            && !images
                .iter()
                .any(|known| image_key(known) == image_key(&image))
        {
            images.push(image);
        }
    }
}

fn media_type(content_type: Option<&str>, top: &str) -> Option<String> {
    let mime: Mime = content_type?.trim().parse().ok()?;
    (mime.type_() == top).then(|| mime.essence_str().to_owned())
}

async fn fetch_json<F: Fetch>(fetch: &F, url: &Url, accept: &'static str) -> Option<Value> {
    let response = fetch.get(url, accept).await.ok()?;
    let body = response.body(MAX_BODY_BYTES).await?;
    serde_json::from_slice::<Value>(&body)
        .ok()
        .filter(Value::is_object)
}

fn public_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn public_media(url: Option<&str>) -> Option<String> {
    parse_public_url(url?, None).map(String::from)
}

async fn preview_page<F: Fetch>(fetch: &F, url: &Url) -> Result<Preview, ScrapeError> {
    let known = async {
        match oembed::endpoint(url) {
            Some(endpoint) => fetch_json(fetch, &endpoint, "application/json").await,
            None => None,
        }
    };
    let (page, known) = join(fetch.get(url, "text/html"), known).await;

    let base = page.as_ref().map_or_else(|_| url.clone(), Response::url);
    let html = match page {
        Err(error) => Err(ScrapeError::Fetch(error)),
        Ok(page) => {
            let content_type = page.header("content-type");
            if let Some(mime) = media_type(content_type.as_deref(), "video") {
                let size = to_size(page.header("content-length").as_deref()).unwrap_or(0);
                let video = to_video(Some(base.as_str()), &base, Some(&mime), None, None)
                    .ok_or(ScrapeError::Unsupported)?;
                if size > MAX_DIRECT_VIDEO_BYTES {
                    return Err(ScrapeError::TooLarge);
                }
                return Ok(Preview {
                    video: Some(video),
                    ..Preview::default()
                });
            }
            if let Some(mime) =
                media_type(content_type.as_deref(), "image").filter(|mime| mime != "image/svg+xml")
            {
                let image = to_image(Some(base.as_str()), None, None, None)
                    .ok_or(ScrapeError::Unsupported)?;
                return Ok(Preview {
                    tags: BTreeMap::from([("og:image:type".to_owned(), mime)]),
                    images: vec![image],
                    ..Preview::default()
                });
            }
            if content_type.is_some_and(|content_type| content_type.contains("text/html")) {
                page.body(MAX_BODY_BYTES)
                    .await
                    .map(|body| html::read_page(&body, &base))
                    .ok_or(ScrapeError::Fetch(FetchError::Network))
            } else {
                Err(ScrapeError::Unsupported)
            }
        }
    };
    let html = match html {
        Ok(page) => Some(page),
        Err(error) if known.is_none() => return Err(error),
        Err(_) => None,
    };

    let (mut preview, oembed, activity, misskey_note) = html
        .map(|page| (page.preview, page.oembed, page.activity, page.misskey_note))
        .unwrap_or_default();
    if let Some(known) = known {
        oembed::merge(&mut preview, &known, true);
        if let Some(post) = oembed::post(&known, &preview.images) {
            preview = with_post(preview, post);
        }
    } else if let Some(oembed) = oembed {
        let complete = preview.tags.contains_key("og:title")
            && preview.tags.contains_key("og:description")
            && !preview.images.is_empty();
        if !complete
            && let Some(discovered) = parse_public_url(&oembed, Some(&base))
            && let Some(found) = fetch_json(fetch, &discovered, "application/json").await
        {
            oembed::merge(&mut preview, &found, false);
        }
    }
    let activity = activity
        .and_then(|activity| parse_public_url(&activity, Some(&base)))
        .or_else(|| misskey_note.then(|| url.clone()));
    if preview.post.is_none()
        && let Some(activity) = activity
        && let Some(post) = activity::note(fetch, &activity).await
    {
        preview = with_post(preview, post);
    }
    Ok(preview)
}
