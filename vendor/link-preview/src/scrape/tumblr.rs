use futures_util::future::join;
use url::Url;

use super::{
    Fetch, Preview, ScrapeError, image_media, leading_digits, preview_page, set_tag, with_post,
};
use crate::note::{Post, PostAuthor};

fn is_tumblr_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn link(blog: &str, id: &str) -> Option<(String, Url)> {
    let render = Url::parse(&format!("https://tpmblr.com/{blog}/{id}")).ok()?;
    Some((blog.to_owned(), render))
}

/// The blog name and the page that renders the post.
pub(super) fn post_link(url: &Url) -> Option<(String, Url)> {
    let host = url.host_str()?;
    if let Some(blog) = host
        .strip_suffix(".tumblr.com")
        .filter(|blog| is_tumblr_name(blog) && *blog != "www")
    {
        let id = leading_digits(url.path().strip_prefix("/post/")?)?;
        return link(blog, id);
    }
    if !matches!(host, "tumblr.com" | "www.tumblr.com") {
        return None;
    }
    let mut segments = url.path().strip_prefix('/')?.split('/');
    let blog = segments.next().filter(|blog| is_tumblr_name(blog))?;
    let id = leading_digits(segments.next()?)?;
    link(blog, id)
}

pub(super) async fn preview_post<F: Fetch>(
    fetch: &F,
    url: &Url,
    blog: &str,
    render: &Url,
) -> Result<Preview, ScrapeError> {
    let (preview, fxtumblr) = join(preview_page(fetch, url), preview_page(fetch, render)).await;
    let mut preview = match (preview, fxtumblr) {
        (Ok(mut preview), Ok(fxtumblr))
            if preview.images.is_empty() && !fxtumblr.images.is_empty() =>
        {
            preview.images = fxtumblr.images;
            preview
        }
        // The post's own page says more about why than the render does.
        (Err(error), Err(_)) => return Err(error),
        (preview, fxtumblr) => preview.or(fxtumblr)?,
    };
    set_tag(&mut preview.tags, "og:site_name", Some("Tumblr"));
    let post = Post {
        url: Some(url.to_string()),
        author: PostAuthor {
            handle: Some(blog.to_owned()),
            url: Some(format!("https://{blog}.tumblr.com")),
            ..PostAuthor::default()
        },
        text: preview.tags.get("og:description").cloned(),
        media: preview.images.iter().map(image_media).collect(),
        ..Post::default()
    };
    Ok(with_post(preview, post))
}
