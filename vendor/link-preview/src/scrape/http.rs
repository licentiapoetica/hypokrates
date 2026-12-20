use std::sync::Arc;

use url::Url;

use super::{Fetch, FetchError, Response};
use crate::public_url::{is_public_address, parse_public_url};

const MAX_REDIRECTS: usize = 10;

#[derive(Debug, Clone)]
pub struct ReqwestFetch(reqwest::Client);

impl ReqwestFetch {
    /// Refuses redirects to and addresses on non-public hosts.
    ///
    /// # Errors
    ///
    /// When `reqwest` cannot build the client.
    pub fn new(builder: reqwest::ClientBuilder) -> reqwest::Result<Self> {
        let redirect = reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= MAX_REDIRECTS {
                attempt.error("too many redirects")
            } else if parse_public_url(attempt.url().as_str(), None).is_some() {
                attempt.follow()
            } else {
                attempt.stop()
            }
        });
        builder
            .redirect(redirect)
            .dns_resolver(Arc::new(PublicResolver))
            .build()
            .map(Self)
    }
}

impl Fetch for ReqwestFetch {
    type Response = reqwest::Response;

    async fn get(&self, url: &Url, accept: &'static str) -> Result<reqwest::Response, FetchError> {
        let response = self
            .0
            .get(url.clone())
            .header(reqwest::header::ACCEPT, accept)
            .send()
            .await
            .map_err(|error| {
                if error.is_timeout() {
                    FetchError::Timeout
                } else {
                    FetchError::Network
                }
            })?;
        let status = response.status();
        if status.is_success() {
            Ok(response)
        } else {
            Err(FetchError::Status(status.as_u16()))
        }
    }
}

impl Response for reqwest::Response {
    fn url(&self) -> Url {
        reqwest::Response::url(self).clone()
    }

    fn header(&self, name: &str) -> Option<String> {
        let value = self.headers().get(name)?.to_str().ok()?;
        Some(value.to_owned())
    }

    async fn body(mut self, limit: usize) -> Option<Vec<u8>> {
        let mut body = Vec::new();
        while body.len() < limit {
            let Some(chunk) = self.chunk().await.ok()? else {
                break;
            };
            let room = limit - body.len();
            body.extend_from_slice(chunk.get(..room).unwrap_or(&chunk));
        }
        Some(body)
    }
}

struct PublicResolver;

impl reqwest::dns::Resolve for PublicResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let addresses: Vec<_> = tokio::net::lookup_host((name.as_str(), 0))
                .await?
                .filter(|address| is_public_address(address.ip()))
                .collect();
            if addresses.is_empty() {
                return Err("the host has no public address".into());
            }
            Ok(Box::new(addresses.into_iter()) as reqwest::dns::Addrs)
        })
    }
}
