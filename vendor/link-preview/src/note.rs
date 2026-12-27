use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

use crate::time::{rfc3339, rfc3339_millis};

pub const NOTE: &str = "note";

const QUOTE: &str = "1";

pub(crate) const MAX_MEDIA: usize = 10;

/// Media URLs are mxc URIs in a `/preview_url` answer or a bundle, and
/// `created_at` is in milliseconds since the Unix epoch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Post {
    pub url: Option<String>,
    pub author: PostAuthor,
    pub text: Option<String>,
    /// The language `text` was machine translated from, as the source names it.
    pub translated_from: Option<String>,
    pub created_at: Option<u64>,
    pub media: Vec<PostMedia>,
    pub stats: Option<PostStats>,
    pub sensitivity: Option<Sensitivity>,
    /// Only what the author wrote, never a generic warning.
    pub sensitivity_reason: Option<String>,
    pub quote: Option<Box<Post>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostAuthor {
    pub name: Option<String>,
    /// Without a leading `@`.
    pub handle: Option<String>,
    pub avatar: Option<String>,
    /// An `EncryptedFile`, in place of `avatar`, left for the caller to validate.
    pub avatar_encrypted: Option<Value>,
    pub avatar_size: Option<u64>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PostMediaKind {
    #[default]
    Image,
    Video,
    /// A looping silent video.
    Gif,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PostMedia {
    pub kind: PostMediaKind,
    pub url: Option<String>,
    /// An `EncryptedFile`, in place of `url`, left for the caller to validate.
    pub encrypted: Option<Value>,
    pub size: Option<u64>,
    pub mime: Option<String>,
    pub width: Option<u64>,
    pub height: Option<u64>,
    pub alt: Option<String>,
    /// A bundle keeps only this for a video it could not upload.
    pub poster: Option<String>,
    /// An `EncryptedFile`, in place of `poster`, left for the caller to validate.
    pub poster_encrypted: Option<Value>,
    pub poster_size: Option<u64>,
}

impl PostMedia {
    fn has_source(&self) -> bool {
        self.url.is_some()
            || self.encrypted.is_some()
            || self.poster.is_some()
            || self.poster_encrypted.is_some()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PostStats {
    pub replies: Option<u64>,
    pub reposts: Option<u64>,
    pub likes: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sensitivity {
    Graphic,
    Inappropriate,
    Spoiler,
}

impl Sensitivity {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Graphic => "graphic",
            Self::Inappropriate => "inappropriate",
            Self::Spoiler => "spoiler",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "graphic" => Some(Self::Graphic),
            "inappropriate" => Some(Self::Inappropriate),
            "spoiler" => Some(Self::Spoiler),
            _ => None,
        }
    }
}

/// `og:image`, then `og:image:1`, `og:image:2`... with their structured
/// properties, and the MSC4095 `matrix:image:encrypted` and `matrix:image:size`
/// numbered the same way.
pub(crate) fn media_key(
    namespace: &str,
    kind: &str,
    index: usize,
    property: Option<&str>,
) -> String {
    let mut key = format!("{namespace}:{kind}");
    if index > 0 {
        key.push(':');
        key.push_str(&index.to_string());
    }
    if let Some(property) = property {
        key.push(':');
        key.push_str(property);
    }
    key
}

struct Reader<'a> {
    tags: &'a Map<String, Value>,
    prefix: &'a str,
}

impl Reader<'_> {
    fn get(&self, key: &str) -> Option<&Value> {
        self.tags.get(&format!("{}{key}", self.prefix))
    }

    fn text(&self, key: &str) -> Option<String> {
        let text = self.get(key)?.as_str()?.trim();
        (!text.is_empty()).then(|| text.to_owned())
    }

    fn number(&self, key: &str) -> Option<u64> {
        match self.get(key)? {
            Value::Number(number) => number.as_u64(),
            Value::String(text) => text.trim().parse().ok(),
            _ => None,
        }
    }

    fn file(&self, key: &str) -> Option<Value> {
        self.get(key).filter(|file| file.is_object()).cloned()
    }

    fn media(&self, kind: &str, index: usize, media: PostMediaKind) -> Option<PostMedia> {
        let og = |property| media_key("og", kind, index, property);
        let matrix = |property| media_key("matrix", kind, index, Some(property));
        let gif = self.get(&og(Some("io.github.licentiapoetica.hypokrates.gif")))
            == Some(&Value::Bool(true));
        let video = media != PostMediaKind::Image;
        let read = PostMedia {
            kind: if gif { PostMediaKind::Gif } else { media },
            url: self.text(&og(None)),
            encrypted: self.file(&matrix("encrypted")),
            size: self.number(&matrix("size")),
            mime: self.text(&og(Some("type"))),
            width: self.number(&og(Some("width"))),
            height: self.number(&og(Some("height"))),
            alt: self.text(&og(Some("alt"))),
            poster: self
                .text(&og(Some("io.github.licentiapoetica.hypokrates.poster")))
                .filter(|_| video),
            poster_encrypted: self
                .file(&matrix(
                    "io.github.licentiapoetica.hypokrates.poster:encrypted",
                ))
                .filter(|_| video),
            poster_size: self
                .number(&matrix("io.github.licentiapoetica.hypokrates.poster:size"))
                .filter(|_| video),
        };
        read.has_source().then_some(read)
    }

    fn post(&self, quote: bool) -> Option<Post> {
        if self.text("og:type").as_deref() != Some(NOTE) {
            return None;
        }
        let handle = self.text("note:author:handle");
        let relations: Vec<&str> = match self.get("note:relation") {
            Some(Value::Array(relations)) => relations.iter().filter_map(Value::as_str).collect(),
            Some(Value::String(relation)) => vec![relation.as_str()],
            _ => Vec::new(),
        };
        let count = |relation: &str| {
            self.number(&format!("note:relation:{relation}"))
                .filter(|_| relations.contains(&relation))
        };
        let stats = PostStats {
            replies: count("reply"),
            reposts: count("boost"),
            likes: count("like"),
        };
        let mut media = Vec::new();
        for (kind, as_kind) in [
            ("image", PostMediaKind::Image),
            ("video", PostMediaKind::Video),
        ] {
            media.extend((0..MAX_MEDIA).filter_map(|index| self.media(kind, index, as_kind)));
        }
        let quote = self
            .text("note:relation:quoted_note")
            .filter(|_| quote && relations.contains(&"quoted_note"))
            .filter(|id| is_identifier(id))
            .and_then(|id| {
                Reader {
                    tags: self.tags,
                    prefix: &format!("related:{id}:"),
                }
                .post(false)
            });
        Some(Post {
            url: self.text("og:url"),
            author: PostAuthor {
                name: self
                    .text("note:author")
                    .filter(|name| Some(name) != handle.as_ref()),
                handle,
                avatar: self.text("note:author:image"),
                avatar_encrypted: self.file("note:author:image:encrypted"),
                avatar_size: self.number("note:author:image:size"),
                url: self.text("note:author:url"),
            },
            text: self.text("note:content"),
            translated_from: self.text("note:content:translated_from"),
            created_at: self
                .text("note:published_time")
                .as_deref()
                .and_then(rfc3339_millis),
            media,
            stats: (stats != PostStats::default()).then_some(stats),
            sensitivity: self
                .text("note:sensitivity")
                .as_deref()
                .and_then(Sensitivity::parse),
            sensitivity_reason: self.text("note:sensitivity:reason"),
            quote: quote.map(Box::new),
        })
    }
}

fn is_identifier(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

struct Writer<'a> {
    tags: &'a mut Map<String, Value>,
    prefix: &'a str,
}

impl Writer<'_> {
    fn put(&mut self, key: &str, value: Option<impl Into<Value>>) {
        if let Some(value) = value {
            self.tags
                .insert(format!("{}{key}", self.prefix), value.into());
        }
    }

    fn media(&mut self, kind: &str, index: usize, media: &PostMedia) {
        let og = |property| media_key("og", kind, index, property);
        self.put(&og(None), media.url.clone());
        self.put(&og(Some("type")), media.mime.clone());
        self.put(&og(Some("width")), media.width);
        self.put(&og(Some("height")), media.height);
        self.put(&og(Some("alt")), media.alt.clone());
        if media.kind == PostMediaKind::Gif {
            self.put(
                &og(Some("io.github.licentiapoetica.hypokrates.gif")),
                Some(true),
            );
        }
        self.put(
            &og(Some("io.github.licentiapoetica.hypokrates.poster")),
            media.poster.clone(),
        );
        let matrix = |property| media_key("matrix", kind, index, Some(property));
        self.put(&matrix("encrypted"), media.encrypted.clone());
        self.put(&matrix("size"), media.size);
        self.put(
            &matrix("io.github.licentiapoetica.hypokrates.poster:encrypted"),
            media.poster_encrypted.clone(),
        );
        self.put(
            &matrix("io.github.licentiapoetica.hypokrates.poster:size"),
            media.poster_size,
        );
    }

    fn post(&mut self, post: &Post, quote: bool) {
        self.put("og:type", Some(NOTE));
        if !self.prefix.is_empty() {
            self.put("og:url", post.url.clone());
        }
        let author = &post.author;
        self.put("note:author", author.name.clone().or(author.handle.clone()));
        self.put("note:author:handle", author.handle.clone());
        self.put("note:author:url", author.url.clone());
        self.put("note:author:image", author.avatar.clone());
        self.put(
            "note:author:image:encrypted",
            author.avatar_encrypted.clone(),
        );
        self.put("note:author:image:size", author.avatar_size);
        self.put("note:content", post.text.clone());
        self.put("note:content:translated_from", post.translated_from.clone());
        self.put("note:published_time", post.created_at.and_then(rfc3339));

        let stats = post.stats.unwrap_or_default();
        let quote = post.quote.as_deref().filter(|_| quote);
        let relations: Vec<(&str, Option<String>)> = [
            ("like", stats.likes.map(|count| count.to_string())),
            ("boost", stats.reposts.map(|count| count.to_string())),
            ("reply", stats.replies.map(|count| count.to_string())),
            ("quoted_note", quote.map(|_| QUOTE.to_owned())),
        ]
        .into_iter()
        .filter(|(_, value)| value.is_some())
        .collect();
        if !relations.is_empty() {
            self.put(
                "note:relation",
                Some(relations.iter().map(|(name, _)| *name).collect::<Vec<_>>()),
            );
        }
        for (name, value) in relations {
            self.put(&format!("note:relation:{name}"), value);
        }
        self.put(
            "note:sensitivity",
            post.sensitivity.map(Sensitivity::as_str),
        );
        self.put("note:sensitivity:reason", post.sensitivity_reason.clone());

        // Clients that only read the plain `og:image` must not show sensitive media unblurred.
        let first = usize::from(post.sensitivity.is_some());
        for (kind, images) in [("image", true), ("video", false)] {
            let media = post
                .media
                .iter()
                .filter(|media| (media.kind == PostMediaKind::Image) == images);
            for (index, media) in (first..MAX_MEDIA).zip(media) {
                self.media(kind, index, media);
            }
        }

        if let Some(quote) = quote {
            Writer {
                tags: self.tags,
                prefix: &format!("related:{QUOTE}:"),
            }
            .post(quote, false);
        }
    }
}

impl Post {
    #[must_use]
    pub fn read(tags: &Map<String, Value>) -> Option<Self> {
        Reader { tags, prefix: "" }.post(true)
    }

    /// Leaves the preview's own `og:url` alone.
    pub fn write(&self, tags: &mut Map<String, Value>) {
        Writer { tags, prefix: "" }.post(self, true);
    }

    /// The avatars and posters count as images.
    #[must_use]
    pub fn media_urls(&self) -> Vec<(&str, PostMediaKind)> {
        let mut urls: Vec<_> = self
            .author
            .avatar
            .as_deref()
            .map(|avatar| (avatar, PostMediaKind::Image))
            .into_iter()
            .chain(self.media.iter().flat_map(|media| {
                let url = media.url.as_deref().map(|url| (url, media.kind));
                let poster = media
                    .poster
                    .as_deref()
                    .map(|poster| (poster, PostMediaKind::Image));
                url.into_iter().chain(poster)
            }))
            .collect();
        if let Some(quote) = &self.quote {
            urls.extend(quote.media_urls());
        }
        urls
    }

    /// Replaces every unencrypted media URL with what `map` returns, dropping
    /// the URLs it returns `None` for, then the media left with nothing to
    /// show. A quote of a quote is dropped too.
    #[must_use]
    pub fn map_media(self, map: &mut impl FnMut(&str) -> Option<String>) -> Self {
        let quote = self.quote.map(|quote| {
            Box::new(Self {
                quote: None,
                ..quote.map_media(map)
            })
        });
        Self {
            author: PostAuthor {
                avatar: self.author.avatar.as_deref().and_then(&mut *map),
                ..self.author
            },
            media: self
                .media
                .into_iter()
                .filter_map(|media| {
                    let mapped = PostMedia {
                        url: media.url.as_deref().and_then(&mut *map),
                        poster: media.poster.as_deref().and_then(&mut *map),
                        ..media
                    };
                    mapped.has_source().then_some(mapped)
                })
                .collect(),
            quote,
            ..self
        }
    }
}

impl Serialize for Post {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut tags = Map::new();
        self.write(&mut tags);
        tags.serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::{Post, PostAuthor, PostMedia, PostMediaKind, PostStats, Sensitivity};
    use serde_json::{Map, Value, json};

    fn image(url: &str) -> PostMedia {
        PostMedia {
            kind: PostMediaKind::Image,
            url: Some(url.to_owned()),
            ..PostMedia::default()
        }
    }

    fn tags(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(tags) => tags,
            _ => Map::new(),
        }
    }

    #[test]
    fn writes_the_note_keys() {
        let post = Post {
            url: Some("https://social.example/1".to_owned()),
            author: PostAuthor {
                name: Some("Josie".to_owned()),
                handle: Some("josie".to_owned()),
                avatar: Some("mxc://s/face".to_owned()),
                url: Some("https://social.example/josie".to_owned()),
                ..PostAuthor::default()
            },
            text: Some("hello".to_owned()),
            translated_from: None,
            created_at: Some(1_791_763_200_000),
            media: vec![
                PostMedia {
                    width: Some(4),
                    alt: Some("a cat".to_owned()),
                    ..image("mxc://s/cat")
                },
                PostMedia {
                    url: None,
                    encrypted: Some(json!({ "url": "mxc://s/e" })),
                    size: Some(9),
                    ..image("")
                },
                PostMedia {
                    kind: PostMediaKind::Gif,
                    mime: Some("video/mp4".to_owned()),
                    ..image("mxc://s/gif")
                },
            ],
            stats: Some(PostStats {
                replies: Some(3),
                reposts: None,
                likes: Some(2),
            }),
            sensitivity: Some(Sensitivity::Spoiler),
            sensitivity_reason: Some("Star Wars".to_owned()),
            quote: Some(Box::new(Post {
                url: Some("https://social.example/0".to_owned()),
                text: Some("quoted".to_owned()),
                quote: Some(Box::default()),
                ..Post::default()
            })),
        };
        let written = serde_json::to_value(&post).unwrap_or_default();
        assert_eq!(
            written,
            json!({
                "og:type": "note",
                "note:author": "Josie",
                "note:author:handle": "josie",
                "note:author:url": "https://social.example/josie",
                "note:author:image": "mxc://s/face",
                "note:content": "hello",
                "note:published_time": "2026-10-12T00:00:00.000Z",
                "note:relation": ["like", "reply", "quoted_note"],
                "note:relation:like": "2",
                "note:relation:reply": "3",
                "note:relation:quoted_note": "1",
                "note:sensitivity": "spoiler",
                "note:sensitivity:reason": "Star Wars",
                "og:image:1": "mxc://s/cat",
                "og:image:1:width": 4,
                "og:image:1:alt": "a cat",
                "matrix:image:2:encrypted": { "url": "mxc://s/e" },
                "matrix:image:2:size": 9,
                "og:video:1": "mxc://s/gif",
                "og:video:1:type": "video/mp4",
                "og:video:1:io.github.licentiapoetica.hypokrates.gif": true,
                "related:1:og:type": "note",
                "related:1:og:url": "https://social.example/0",
                "related:1:note:content": "quoted",
            })
        );

        let mut read = Post::read(&tags(written)).unwrap_or_default();
        read.url = Some("https://social.example/1".to_owned());
        let mut expected = post;
        expected.quote = expected.quote.map(|quote| {
            Box::new(Post {
                quote: None,
                ..*quote
            })
        });
        assert_eq!(read, expected);
    }

    #[test]
    fn reads_only_notes_and_skips_what_it_cannot_read() {
        assert!(Post::read(&tags(json!({ "og:title": "x", "note:content": "y" }))).is_none());
        let post = Post::read(&tags(json!({
            "og:type": "note",
            "og:url": "https://social.example/1",
            "note:author": "josie",
            "note:author:handle": "josie",
            "note:content": 5,
            "note:published_time": "yesterday",
            "note:relation": "like",
            "note:relation:like": 7,
            "note:relation:boost": "4",
            "note:relation:quoted_note": "../x",
            "note:sensitivity": "scary",
            "og:image": ["mxc://s/a"],
            "og:image:2": "mxc://s/b",
            "og:image:2:width": "wide",
            "matrix:image:3:encrypted": "not a file",
            "related:../x:og:type": "note",
        })))
        .unwrap_or_default();
        assert_eq!(post.url.as_deref(), Some("https://social.example/1"));
        assert_eq!(post.author.name, None);
        assert_eq!(post.author.handle.as_deref(), Some("josie"));
        assert_eq!(post.text, None);
        assert_eq!(post.created_at, None);
        assert_eq!(
            post.stats,
            Some(PostStats {
                likes: Some(7),
                ..PostStats::default()
            })
        );
        assert_eq!(post.sensitivity, None);
        assert_eq!(post.media, [image("mxc://s/b")]);
        assert!(post.quote.is_none());
    }

    #[test]
    fn keeps_a_video_by_its_poster_alone() {
        let post = Post {
            media: vec![PostMedia {
                kind: PostMediaKind::Video,
                url: None,
                width: Some(16),
                poster_encrypted: Some(json!({ "url": "mxc://s/still" })),
                poster_size: Some(5),
                ..image("")
            }],
            ..Post::default()
        };
        let written = serde_json::to_value(&post).unwrap_or_default();
        assert_eq!(
            written,
            json!({
                "og:type": "note",
                "og:video:width": 16,
                "matrix:video:io.github.licentiapoetica.hypokrates.poster:encrypted": { "url": "mxc://s/still" },
                "matrix:video:io.github.licentiapoetica.hypokrates.poster:size": 5,
            })
        );
        assert_eq!(Post::read(&tags(written)).unwrap_or_default(), post);
        assert!(
            Post::read(&tags(json!({
                "og:type": "note",
                "og:image:io.github.licentiapoetica.hypokrates.poster": "mxc://s/still",
            })))
            .is_some_and(|post| post.media.is_empty())
        );
    }

    #[test]
    fn maps_media_and_drops_a_quote_of_a_quote() {
        let post = Post {
            author: PostAuthor {
                avatar: Some("mxc://s/a".to_owned()),
                ..PostAuthor::default()
            },
            media: vec![
                image("mxc://s/1"),
                image("mxc://s/2"),
                PostMedia {
                    url: None,
                    encrypted: Some(json!({})),
                    size: Some(3),
                    ..image("")
                },
            ],
            quote: Some(Box::new(Post {
                quote: Some(Box::default()),
                ..Post::default()
            })),
            ..Post::default()
        };
        assert_eq!(
            post.media_urls(),
            [
                ("mxc://s/a", PostMediaKind::Image),
                ("mxc://s/1", PostMediaKind::Image),
                ("mxc://s/2", PostMediaKind::Image),
            ]
        );
        let mapped = post.map_media(&mut |url| url.ends_with('1').then(|| format!("{url}!")));
        assert_eq!(mapped.author.avatar, None);
        assert_eq!(mapped.media.len(), 2);
        assert_eq!(
            mapped.media.first().and_then(|media| media.url.as_deref()),
            Some("mxc://s/1!")
        );
        assert!(mapped.quote.is_some_and(|quote| quote.quote.is_none()));
    }
}
