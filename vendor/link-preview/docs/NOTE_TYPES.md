# Note object types/shapes

Currently, all link previews look the same. This is not an acceptable way to
represent every link. Links can go to many objects: articles, blogs, microblog
posts, videos, etc. We don't have a great way of conveying this information, and
every website is previewed like an article, with hacks to make things like
posts, git repositories, etc, fit into this mold.

This pseudo-MSC suggests extending the preview format, using OpenGraph,
heuristics, and ActivityPub where possible.

Here's a sample ActivityPub post (well, "note"), from Soliditas
(probably pre-this-repo):

```json
{
  "og:title": "josie deer josie (j0lol@app.wafrn.net)",
  "og:description": "forgotten to take her meds award -josie",
  "og:site_name": "app.wafrn.net",
  "io.github.licentiapoetica.hypokrates.theme_color": "#20262e"
}
```

This conveys little to a prospective client on how to render this post. What
about something like this:


```json
{
  "object:shape": "note",
  "object/note:author": "josie deer josie (j0lol@app.wafrn.net)",
  "object/note:content": "forgotten to take her meds award -josie",
  "og:site_name": "app.wafrn.net",
  "io.github.licentiapoetica.hypokrates.theme_color": "#20262e"
}
```

This tells us a lot more: this is a post, it has an author, and a content. We
could also fill in the opengraph data as a fallback, for other clients.

Here's an article:

```json
{
  "og:title": "Embedded Rust, the Playstation 1, and the RP2040",
  "og:site_name": "nepi.gay",
  "og:type": "article",
  "og:description": "Documenting some things I learned while writing firmware to allow USB controllers to communicate with the original Playstation.",
  "og:image": "mxc://gifs.sable.moe/og_aHR0cHM6Ly9uZXBpLmdheS9hcnRpY2xlcy9wbGF5c3RhdGlvbi1hZGFwdGVyL2NvdmVyLmpwZw"
}
```

Interesting! We have an `og:type`: `article`. This tells us a lot about the
page. In fact, we can use/abuse OpenGraph here, instead of using our own syntax,
and this is what this specification is _really_ about.

---

# OpenGraph Extensions for Sable

Sable specifies new OpenGraph namespaces:

- `note:`, Namespace URI: `https://sable.moe/ns/note#`
- `related:`, Namespace URI: `https://sable.moe/ns/related#`

These SHOULD be specified like so before using any of these extensions.
(Though it's weird [XML stuff](https://developer.mozilla.org/en-US/docs/Web/API/Attr/prefix) anyway who cares.)

```html
<head prefix="note: https://sable.moe/ns/note#">
<head prefix="related: https://sable.moe/ns/related#">
```

## Object Types

`og:type` values:

`note` - Namespace URI: `https://sable.moe/ns/note#`

- `note:author` - string - Who wrote this note
- `note:author:url` - url -  A URL to this author's webpage
- `note:content` - string - The plain body content of this note, or a trucation/preview thereof
- `note:content:translated_from` - string - Set when `note:content` is a machine translation: the language code of the original, as the source names it (`ja`)
- `note:relation` - [array](https://ogp.me/#array) [relation](#relations) - Signals to a parser which relations have been specified. See section ['Relations'](#relations)
- `note:sensitivity` - [sensitivity enum](#sensitivity) - Warnings shown before viewing this note
- `note:sensitivity:reason` - string - See section ['Sensitivity reason'](#sensitivity-reason)

Related, but should be namespaced under `og`:
- `og:url` - url -  A URL to this note
- `og:image` - [array](https://ogp.me/#array) [image](https://ogp.me/#structured:~:text=The%20og%3Aimage%20property%20has%20some%20optional%20structured%20properties) - Attached image(s) to this note
- `og:video` - [array](https://ogp.me/#array) [video](https://ogp.me/#structured:~:text=The%20og%3Avideo%20tag%20has%20the%20identical%20tags%20as%20og%3Aimage) - Attached video(s) to this note
- `og:audio` - [array](https://ogp.me/#array) [audio](https://ogp.me/#structured:~:text=The%20og%3Aaudio%20tag%20only%20has%20the%20first%203%20properties%20available) - Attached audio file(s) to this note

Implementations [MIGHT](https://www.rfc-editor.org/info/rfc6919/#section-9)
duplicate `note:content` to `og:description` for backwards compatability.

## Sensitivity

Some social medias support "gating" a message by a warning. A user may want to
know this before viewing the media, so it should be surfaced.

Supported values are:

- `graphic`: Media or text that might be upsetting to view or read
- `inappropriate`: Media or text that might be sexual of nature, "Not Safe For Work", etc
- `spoiler`: Media or text is not graphic or inapproriate, but has been hidden for an effect, i.e. comedy, or spoiler discussion for media

When displaying a note to a user, implementations SHOULD show a warning before
viewing the underlying content. This includes ONLY note content and any media
attached to the note, not relations, author, website name, etc.

### Sensitivity reason

Sensitivitity labels also support a reason. This MUST be a user-defined reason,
for example a Fediverse 'content warning', web pages MUST NOT display a generic
reason in case of no user input, so that this text can be localised properly.

For example:

```html
<head prefix="note: https://sable.moe/ns/note#">
<meta property="og:type" content="note">
<meta property="note:author" content="Josie Forest">
<meta property="note:author:url" content="https://social.example/profile/josie_forest">
<meta property="note:content" content="i can't believe darth vader is luke skywalker's father wow">
<meta property="note:sensitivity" content="spoiler">
<meta property="note:sensitivity:reason" content="Star Wars: The Empire Strikes Back">
```

## Relations

Relations surface other parts of a social network within a post. The supported
ones are `quoted_note`, `like`, `boost`, and `reply`. These are generic names,
and meant to be an analogue to most social media formats, and should be shown
to the user as such.

- `note:relation:like` - integer - Amount of "likes" on this note. This may be hard to translate to all social media platforms, and should either be omitted or given a custom relation in that case.
- `note:relation:boost` - integer - Amount of "boosts" to this note. This is analagous to "retweets", "reposts", etc on most platforms. This may be hard to translate to all social media platforms, and should either be omitted or given a custom relation in that case.
- `note:relation:reply` - integer - Amount of replies to this note.
- `note:relation:quoted_note` - [identifier](#identifiers) [related note](#related-notes) - An attached note, usually displayed within the note.

### Identifiers

An identifier is an alphanumeric string, of any format, with permitted symbols `-_`.
It SHOULD not be larger than 64 characters. Implementations are encouraged to
reuse their note identifiers, if possible, otherwise using a basic stable,
noncolliding index like `1`, `2`, etc.

### Related notes

This is a nested data structure, and perhaps a recursive one. Implementations
SHOULD not allow a related note to contain a related note. As a note is its own
object, specifying it means that it gets the same amount of expressiveness as
its parent. A related note is assumed to be `og:type`: `note`, and SHOULD NOT be
any other type.

`related:`, Namespace URI: `https://sable.moe/ns/related#`

- `related:$IDENTIFIER:og:type` - enum - **MUST** be `note`, to allow for future related object types.
- `related:$IDENTIFIER:og:url` - url - A URL to this note
- `related:$IDENTIFIER:note:author` - string - Who wrote this note
- etc, just surface any OG tag with a `related:$IDENTIFIER:` prefix. 


## Minutia

Future work may include adding the ability to have other kinds of related
objects, e.g. an article object on a note. It may also allow social media
websites to specify a preference for how their media is shown, for example in a
carousel gallery or grid. This specification is hopefully open to future
extensibility.

---

# What does this look like, for Sable, specifically

It's very unlikely that this specification is widely adopted by Twitter,
the Fediverse, Bluesky, et al. This is when we start doing manual parsing.

For Bluesky, the infrastructure is already in place to start doing this, within
Sable, thanks to ATProto's relative openness. We currently have client-side
rendering which does a lot of the work to turn this stuff into a link preview.

For Fediverse software, this is a little more complicated. We can lean on the
ActivityPub specification explicitly specifying `note` types, but consuming
JSON-LD is a laborious task. We will probably reach out to specific
implementors, for example WAFRN, for explicit support, and hope that momentum
can be gained across ActivityPub implementations.

For other social medias, ones which tend not to be as open, we will rely on the
work of proxies and third party tooling, for example `fxtwitter`, where
possible.

**The main point of specifying this**, though, is to give our link previews a
specified "shape", to be sent to the client, instead of sending a bunch of
site-specific data. For example, the post sent before can be specified like so:

```json
{
  "og:type": "note"
  "note:author": "josie deer josie (j0lol@app.wafrn.net)",
  "note:author:url": "https://app.wafrn.net/blog/j0lol",
  "note:content": "forgotten to take her meds award -josie",
  "note:relation": "like",
  "note:relation:like": "2",
  "note:relation": "boost",
  "note:relation:boost": "1",
  "note:relation": "reply",
  "note:relation:reply": "3",
  "og:site_name": "app.wafrn.net",
  "io.github.licentiapoetica.hypokrates.theme_color": "#20262e"
}
```

---

The work of this side-repository is to bring up link previews, and to make them
something that is not so second-class. If we _can_ do this work, we can make
implementations more managable for other projects to pick up, and everyone can
have better link previews, no matter if they are using Sable or Element,
Continuwuity or Synapse, Matrix or Discord or Polyproto.
