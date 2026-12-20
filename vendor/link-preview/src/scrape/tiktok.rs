use url::Url;

use super::{Fetch, Response as _};

const HOSTS: [&str; 3] = ["tiktok.com", "www.tiktok.com", "m.tiktok.com"];

const SHORT_HOSTS: [&str; 2] = ["vm.tiktok.com", "vt.tiktok.com"];

fn is_code(code: &str) -> bool {
    (4..=32).contains(&code.len())
        && code
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// The short link without its query, which only carries tracking.
#[must_use]
pub fn tiktok_short_link(url: &Url) -> Option<Url> {
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let host = url.host_str()?;
    let segments: Vec<&str> = url
        .path_segments()?
        .filter(|part| !part.is_empty())
        .collect();
    let code = match segments[..] {
        [code] if SHORT_HOSTS.contains(&host) => code,
        ["t", code] if HOSTS.contains(&host) => code,
        _ => return None,
    };
    if !is_code(code) {
        return None;
    }
    Url::parse(&format!("https://{host}/{}", segments.join("/"))).ok()
}

/// A `/@handle/video/<id>` or `/@handle/photo/<id>` link, without its query.
fn post_link(url: &Url) -> Option<Url> {
    if !HOSTS.contains(&url.host_str()?) {
        return None;
    }
    match url.path_segments()?.collect::<Vec<_>>()[..] {
        [handle, kind @ ("video" | "photo"), id]
            if handle.len() > 1
                && handle.starts_with('@')
                && !id.is_empty()
                && id.bytes().all(|byte| byte.is_ascii_digit()) =>
        {
            Url::parse(&format!("https://www.tiktok.com/{handle}/{kind}/{id}")).ok()
        }
        _ => None,
    }
}

/// The post a short link redirects to, since the `oembed` endpoint refuses short links.
pub async fn resolve_tiktok_short_link<F: Fetch>(fetch: &F, url: &Url) -> Option<Url> {
    let short = tiktok_short_link(url)?;
    let page = fetch.get(&short, "text/html").await.ok()?;
    post_link(&page.url())
}

#[cfg(test)]
mod tests {
    use std::future::Future;

    use url::Url;

    use super::{resolve_tiktok_short_link, tiktok_short_link};
    use crate::scrape::{Fetch, FetchError, Response};

    struct Landing(Url);

    impl Response for Landing {
        fn url(&self) -> Url {
            self.0.clone()
        }

        fn header(&self, _: &str) -> Option<String> {
            None
        }

        fn body(self, _: usize) -> impl Future<Output = Option<Vec<u8>>> {
            std::future::ready(None)
        }
    }

    impl Fetch for Landing {
        type Response = Self;

        fn get(&self, _: &Url, _: &'static str) -> impl Future<Output = Result<Self, FetchError>> {
            std::future::ready(Ok(Self(self.0.clone())))
        }
    }

    fn short(link: &str) -> Option<String> {
        tiktok_short_link(&Url::parse(link).ok()?).map(String::from)
    }

    async fn resolved(landing: &str) -> Option<String> {
        let landing = Landing(Url::parse(landing).ok()?);
        let short = Url::parse("https://vm.tiktok.com/ZN8HFUosA/").ok()?;
        resolve_tiktok_short_link(&landing, &short)
            .await
            .map(String::from)
    }

    #[test]
    fn only_short_links_are_recognised() {
        for (link, cleaned) in [
            (
                "https://vm.tiktok.com/ZMabc123/",
                "https://vm.tiktok.com/ZMabc123",
            ),
            (
                "http://vt.tiktok.com/ZSabc123",
                "https://vt.tiktok.com/ZSabc123",
            ),
            (
                "https://www.tiktok.com/t/ZTabc123/?_t=x",
                "https://www.tiktok.com/t/ZTabc123",
            ),
        ] {
            assert_eq!(short(link).as_deref(), Some(cleaned), "{link}");
        }
        for link in [
            "https://vm.tiktok.com/",
            "https://vm.tiktok.com/a/b",
            "https://www.tiktok.com/@someone/video/7234567890123456789",
            "https://vm.tiktok.com.evil.example/ZMabc123",
            "ftp://vm.tiktok.com/ZMabc123",
        ] {
            assert!(short(link).is_none(), "{link}");
        }
    }

    #[tokio::test]
    async fn a_short_link_resolves_to_the_post_it_redirects_to() {
        assert_eq!(
            resolved("https://www.tiktok.com/@bretoreta/photo/7711306708072533266?_r=1")
                .await
                .as_deref(),
            Some("https://www.tiktok.com/@bretoreta/photo/7711306708072533266"),
        );
        assert!(resolved("https://www.tiktok.com/?_r=1").await.is_none());
    }
}
