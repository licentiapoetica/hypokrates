# hypokrates-link-preview

Link previews for Matrix, shared by [Soliditas](https://github.com/SableClient/soliditas) and the Sable client.

- `PreviewData` reads a preview from a `/preview_url` answer or from bundled `m.url_previews`, treating every field from a stranger as optional.
- `BundleEntry` writes one entry of `m.url_previews` (and `com.beeper.linkpreviews`).

## Posts

A preview of a social media post follows Sable's Open Graph note extension: `og:type` `note` with `note:` keys, and a quoted post under `related:1:`. They sit with the other keys, in a `/preview_url` answer and in bundled `m.url_previews` entries ([MSC4095](https://github.com/matrix-org/matrix-spec-proposals/pull/4095)). Clients that do not read them still get `og:title` (`Name (@handle)`), `og:description` (the text) and `og:image` (the first image).

```json
{
  "og:type": "note",
  "note:author": "Alice",
  "note:author:handle": "alice.example",
  "note:author:url": "https://bsky.app/profile/alice.example",
  "note:author:image": "mxc://example.org/avatar",
  "note:content": "hello",
  "note:published_time": "2026-10-12T00:00:00.000Z",
  "note:relation": ["like", "boost", "reply", "quoted_note"],
  "note:relation:like": "7",
  "note:relation:boost": "2",
  "note:relation:reply": "3",
  "note:relation:quoted_note": "1",
  "note:sensitivity": "spoiler",
  "note:sensitivity:reason": "Star Wars",
  "og:image": "mxc://example.org/cat",
  "og:image:type": "image/png",
  "og:image:alt": "a cat",
  "og:image:1": "mxc://example.org/dog",
  "og:video": "mxc://example.org/clip",
  "og:video:type": "video/mp4",
  "og:video:io.github.licentiapoetica.hypokrates.gif": true,
  "related:1:og:type": "note",
  "related:1:og:url": "https://bsky.app/profile/bob.example/post/3def",
  "related:1:note:content": "the quoted post"
}
```

An `og:video` that is really a GIF gets `og:video:io.github.licentiapoetica.hypokrates.gif`.

[docs/note-extension.md](docs/note-extension.md) describes how notes are written in JSON: numbered images and videos, uploaded and encrypted media, how a sensitive note keeps its media from clients that do not read notes, and the keys Sable adds.

## License

AGPL-3.0-or-later, see LICENSE.
