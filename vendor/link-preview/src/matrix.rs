use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use crate::note::Post;

pub const BUNDLED_LINK_PREVIEWS: &str = "m.url_previews";

pub const LEGACY_BUNDLED_LINK_PREVIEWS: &str = "com.beeper.linkpreviews";

pub(crate) fn is_theme_color(value: &str) -> bool {
    value.strip_prefix('#').is_some_and(|digits| {
        matches!(digits.len(), 3 | 4 | 6 | 8) && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    })
}

pub(crate) fn is_card(value: &str) -> bool {
    matches!(value, "summary" | "summary_large_image")
}

#[serde_with::apply(_ => #[serde_as(deserialize_as = "serde_with::DefaultOnError")])]
#[serde_with::serde_as]
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PreviewData {
    #[serde(rename = "matrix:matched_url")]
    pub stable_matched_url: Option<String>,
    #[serde(rename = "matched_url")]
    pub legacy_matched_url: Option<String>,
    #[serde(rename = "og:title")]
    pub title: Option<String>,
    #[serde(rename = "og:description")]
    pub description: Option<String>,
    #[serde(rename = "og:site_name")]
    pub site_name: Option<String>,
    /// The `EncryptedFile` of the image, left for the caller to validate.
    #[serde(rename = "matrix:image:encrypted", alias = "beeper:image:encryption")]
    pub encrypted_image: Option<serde_json::Value>,
    #[serde(rename = "og:image")]
    pub image: Option<String>,
    #[serde(rename = "og:image:type")]
    pub image_type: Option<String>,
    #[serde(rename = "og:image:width")]
    pub image_width: Option<u64>,
    #[serde(rename = "og:image:height")]
    pub image_height: Option<u64>,
    #[serde(rename = "og:video")]
    pub video: Option<String>,
    #[serde(rename = "og:video:type")]
    pub video_type: Option<String>,
    #[serde(rename = "og:video:width")]
    pub video_width: Option<u64>,
    #[serde(rename = "og:video:height")]
    pub video_height: Option<u64>,
    #[serde(rename = "og:video:io.github.licentiapoetica.hypokrates.gif")]
    pub video_gif: Option<bool>,
    #[serde(rename = "io.github.licentiapoetica.hypokrates.theme_color")]
    pub theme_color: Option<String>,
    #[serde(rename = "io.github.licentiapoetica.hypokrates.card")]
    pub card: Option<String>,
    #[serde(rename = "io.github.licentiapoetica.hypokrates.author_name")]
    pub author_name: Option<String>,
    #[serde_with(skip_apply)]
    #[serde(skip)]
    pub post: Option<Post>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoData {
    pub source: String,
    pub mime: Option<String>,
    pub width: Option<u64>,
    pub height: Option<u64>,
    pub gif: bool,
}

impl PreviewData {
    #[must_use]
    pub fn read(data: &serde_json::Value) -> Option<Self> {
        let tags = data.as_object()?;
        let mut preview = Self::deserialize(data).ok()?;
        preview.post = Post::read(tags);
        Some(preview)
    }

    #[must_use]
    pub fn video(&self, keep: impl Fn(&str) -> bool) -> Option<VideoData> {
        let source = self.video.as_deref().filter(|source| keep(source))?;
        Some(VideoData {
            source: source.to_owned(),
            mime: self.video_type.clone(),
            width: self.video_width,
            height: self.video_height,
            gif: self.video_gif == Some(true),
        })
    }

    #[must_use]
    pub fn valid_theme_color(&self) -> Option<String> {
        self.theme_color
            .as_deref()
            .filter(|color| is_theme_color(color))
            .map(ToOwned::to_owned)
    }

    #[must_use]
    pub fn valid_card(&self) -> Option<String> {
        self.card
            .as_deref()
            .filter(|card| is_card(card))
            .map(ToOwned::to_owned)
    }
}

#[skip_serializing_none]
#[derive(Debug, Default, Serialize)]
pub struct BundleEntry {
    #[serde(rename = "matrix:matched_url")]
    pub stable_matched_url: Option<String>,
    #[serde(rename = "matched_url")]
    pub legacy_matched_url: Option<String>,
    #[serde(rename = "og:url")]
    pub url: Option<String>,
    #[serde(rename = "og:title")]
    pub title: Option<String>,
    #[serde(rename = "og:description")]
    pub description: Option<String>,
    #[serde(rename = "og:site_name")]
    pub site_name: Option<String>,
    #[serde(rename = "matrix:image:encrypted")]
    pub encrypted_image: Option<serde_json::Value>,
    #[serde(rename = "beeper:image:encryption")]
    pub legacy_encrypted_image: Option<serde_json::Value>,
    #[serde(rename = "matrix:image:size")]
    pub image_size: Option<u64>,
    #[serde(rename = "og:image")]
    pub image: Option<String>,
    #[serde(rename = "og:image:type")]
    pub image_type: Option<String>,
    #[serde(rename = "og:image:width")]
    pub image_width: Option<u64>,
    #[serde(rename = "og:image:height")]
    pub image_height: Option<u64>,
    #[serde(rename = "og:video")]
    pub video: Option<String>,
    #[serde(rename = "og:video:type")]
    pub video_type: Option<String>,
    #[serde(rename = "og:video:width")]
    pub video_width: Option<u64>,
    #[serde(rename = "og:video:height")]
    pub video_height: Option<u64>,
    #[serde(rename = "og:video:io.github.licentiapoetica.hypokrates.gif")]
    pub video_gif: Option<bool>,
    #[serde(rename = "io.github.licentiapoetica.hypokrates.theme_color")]
    pub theme_color: Option<String>,
    #[serde(rename = "io.github.licentiapoetica.hypokrates.card")]
    pub card: Option<String>,
    #[serde(rename = "io.github.licentiapoetica.hypokrates.author_name")]
    pub author_name: Option<String>,
    /// Writes the `og:image` and `og:video` keys of its media over the entry's own.
    #[serde(flatten)]
    pub post: Option<Post>,
}

#[cfg(test)]
mod tests {
    use super::{BundleEntry, PreviewData};
    use serde_json::json;

    #[test]
    fn reads_wrong_typed_fields_as_missing() {
        let data = PreviewData::read(&json!({
            "og:title": "Title",
            "og:description": 5,
            "og:image": ["mxc://x/y"],
            "og:video": "mxc://x/v",
            "og:video:width": -1,
            "io.github.licentiapoetica.hypokrates.card": "summary",
            "io.github.licentiapoetica.hypokrates.theme_color": "#12",
            "beeper:image:encryption": { "url": "mxc://x/e" },
        }))
        .unwrap_or_default();
        assert_eq!(data.title.as_deref(), Some("Title"));
        assert_eq!(data.description, None);
        assert_eq!(data.image, None);
        assert_eq!(data.video(|_| true).and_then(|video| video.width), None);
        assert_eq!(data.valid_card().as_deref(), Some("summary"));
        assert_eq!(data.valid_theme_color(), None);
        assert_eq!(data.encrypted_image, Some(json!({ "url": "mxc://x/e" })));
        assert!(PreviewData::read(&json!(["x"])).is_none());
    }

    #[test]
    fn keeps_only_the_video_the_caller_accepts() {
        let data = PreviewData::read(&json!({ "og:video": "https://cdn.example/clip.mp4" }))
            .unwrap_or_default();
        assert!(data.video(|source| source.starts_with("mxc://")).is_none());
        assert!(data.video(|_| true).is_some());
    }

    #[test]
    fn reads_the_gif_flag_of_a_video() {
        let gif = |flag: serde_json::Value| {
            PreviewData::read(&json!({ "og:video": "mxc://x/v", "og:video:io.github.licentiapoetica.hypokrates.gif": flag }))
                .and_then(|data| data.video(|_| true))
                .is_some_and(|video| video.gif)
        };
        assert!(gif(json!(true)));
        assert!(!gif(json!(false)));
        assert!(!gif(json!("yes")));
    }

    #[test]
    fn a_bundle_entry_writes_only_what_it_has() {
        let entry = BundleEntry {
            stable_matched_url: Some("https://example.org/".to_owned()),
            image_width: Some(640),
            ..BundleEntry::default()
        };
        assert_eq!(
            serde_json::to_value(entry).unwrap_or_default(),
            json!({ "matrix:matched_url": "https://example.org/", "og:image:width": 640 })
        );
    }
}
