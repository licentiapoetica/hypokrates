# Notes in Matrix previews

The note extension describes a note as `<meta>` tags in a page. Matrix previews ([MSC4095](https://github.com/matrix-org/matrix-spec-proposals/pull/4095)) are JSON objects, so this fills in how a note looks there, and adds the few keys Sable needs to draw a post.

We keep the keys flat, like MSC4095 does. A client that has never heard of notes still gets `og:title`, `og:description` and `og:image`, and a page and an event use the same names.

## Arrays

OpenGraph makes an array by repeating a tag. JSON can't repeat a key, so we number them instead.

`note:relation` becomes a JSON array:

```json
"note:relation": ["like", "quoted_note"]
```

Images and videos keep the plain key for the first one, then add an index. Structured properties go after the index:

```html
<meta property="og:image" content="https://example.org/cat.png" />
<meta property="og:image:width" content="640" />
<meta property="og:image" content="https://example.org/dog.png" />
<meta property="og:image:alt" content="a dog" />
```

```json
{
  "og:image": "mxc://example.org/cat",
  "og:image:width": 640,
  "og:image:1": "mxc://example.org/dog",
  "og:image:1:alt": "a dog"
}
```

`og:video` works the same way. Implementations SHOULD NOT write more than ten of each, and readers MUST skip a missing index rather than stop at it.

A related note keeps its `related:$IDENTIFIER:` prefix in front of all of this, for example `related:1:og:image:1`.

## Values

Counts are strings, like every OpenGraph value (`"note:relation:like": "2"`). Widths, heights and sizes are numbers, like in MSC4095. Readers SHOULD accept either for both, because someone will get it wrong.

The note's own URL is the preview's `og:url`. Only related notes carry their own `og:url`.

## Uploaded media

MSC4095 re-uploads `og:image` to the sender's homeserver, and encrypts it in an encrypted room. Note media get the same treatment, numbered like their `og:image`:

```json
{
  "matrix:image:1:encrypted": {
    "url": "mxc://example.org/dog",
    "key": "…",
    "iv": "…",
    "hashes": { "sha256": "…" },
    "v": "v2"
  },
  "matrix:image:1:size": 48213
}
```

When an image is encrypted, its `og:image:1` is left out. The avatar uses `note:author:image:encrypted` and `note:author:image:size`.

Videos are too large to re-upload, so a bundle keeps only their poster, uploaded like an image: `og:video:1:io.github.licentiapoetica.hypokrates.poster` or `matrix:video:1:io.github.licentiapoetica.hypokrates.poster:encrypted`, with no `og:video:1`. To play the video, a reader fetches the link again.

Clients MUST NOT fetch an `https://` URL they find in someone else's bundle. Only `mxc://` media get shown.

## Sensitive media

A client that only knows MSC4095 shows `og:image` as-is, with no warning. So when a note has `note:sensitivity`, its media MUST start at index 1:

```json
{
  "note:sensitivity": "graphic",
  "og:image:1": "mxc://example.org/gore"
}
```

Old clients show nothing, and clients that read notes show the media behind the warning.

## Keys Sable adds

These aren't in the extension yet, but a post looks wrong without them:

- `note:author:handle` - string - The author's handle, without the `@`. `note:author` stays the display name, or the handle when there is no name.
- `note:author:image` - url - The author's avatar
- `note:published_time` - datetime - When the note was posted, as RFC 3339
- `og:video:io.github.licentiapoetica.hypokrates.gif` - boolean - This video is really a GIF: loop it, mute it, hide the controls
- `og:video:io.github.licentiapoetica.hypokrates.poster` - url - A still of the video, shown until it plays

## Minutia

Readers SHOULD keep what they can read and skip the rest. A count that isn't a number is just a missing count, not a reason to drop the whole note. A related note inside a related note is ignored, as the extension asks.

`note:sensitivity` has three values, and fediverse content warnings are free text ("spoilers", "food", "lewd"). Sable maps every content warning to `inappropriate` with the text as the reason, which is often wrong. A `warning` value, meaning "the author warned about something, read the reason", would fit better.

`og:video:io.github.licentiapoetica.hypokrates.gif` mixes namespaces. It could become a `note:` property once there is a nice way to attach one to a single video.
