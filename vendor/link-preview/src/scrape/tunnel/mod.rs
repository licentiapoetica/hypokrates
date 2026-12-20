use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::time::Duration;

use futures_rustls::TlsConnector;
use futures_rustls::rustls::pki_types::ServerName;
use futures_rustls::rustls::{ClientConfig, RootCertStore, crypto::ring};
use futures_util::FutureExt;
use futures_util::future::{BoxFuture, Either, Fuse, select};
use futures_util::io::{AsyncRead, AsyncWrite};
use http_body_util::{BodyExt, Empty};
use hyper::body::{Bytes, Incoming};
use hyper::header::{ACCEPT, ACCEPT_ENCODING, CONNECTION, HOST, LOCATION, USER_AGENT};
use hyper::{Request, StatusCode};
use smol_hyper::rt::FuturesIo;
use url::{Position, Url};

use super::{Fetch, FetchError, Response};
use crate::public_url::parse_public_url;

#[cfg(not(target_family = "wasm"))]
#[path = "native.rs"]
mod socket;
#[cfg(target_family = "wasm")]
#[path = "web.rs"]
mod socket;

use socket::Socket;

/// Offered next to the ticket as a WebSocket subprotocol, the one header a browser can set.
const PROTOCOL: &str = "sable-tunnel";

const MAX_REDIRECTS: usize = 10;

const TIMEOUT: Duration = Duration::from_secs(10);

trait Io: AsyncRead + AsyncWrite + Send {}

impl<T: AsyncRead + AsyncWrite + Send> Io for T {}

/// Drives the socket: the response and its body only arrive while it is polled.
type Connection = Fuse<BoxFuture<'static, hyper::Result<()>>>;

/// Fetches through a tunnel relay, which resolves hosts and refuses non-public addresses.
///
/// Every TCP connection is one WebSocket to the relay, whose close is the end of the stream.
/// A relay that cannot be reached fails the request, it never falls back to a direct fetch.
#[derive(Clone)]
pub struct TunnelFetch(Arc<Inner>);

struct Inner {
    relay: Url,
    ticket: String,
    user_agent: String,
    tls: Option<TlsConnector>,
}

pub struct TunnelResponse {
    url: Url,
    response: hyper::Response<Incoming>,
    connection: Connection,
}

fn take(pending: &mut Vec<u8>, buf: &mut [u8]) -> usize {
    let count = buf.len().min(pending.len());
    for (slot, byte) in buf.iter_mut().zip(pending.drain(..count)) {
        *slot = byte;
    }
    count
}

fn request(url: &Url, user_agent: &str, accept: &str) -> Option<Request<Empty<Bytes>>> {
    Request::get(&url[Position::BeforePath..Position::AfterQuery])
        .header(HOST, &url[Position::BeforeHost..Position::AfterPort])
        .header(USER_AGENT, user_agent)
        .header(ACCEPT, accept)
        .header(ACCEPT_ENCODING, "identity")
        .header(CONNECTION, "close")
        .body(Empty::new())
        .ok()
}

fn is_redirect(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::MOVED_PERMANENTLY
            | StatusCode::FOUND
            | StatusCode::SEE_OTHER
            | StatusCode::TEMPORARY_REDIRECT
            | StatusCode::PERMANENT_REDIRECT
    )
}

fn location(response: &hyper::Response<Incoming>, base: &Url) -> Option<Url> {
    let location = response.headers().get(LOCATION)?.to_str().ok()?;
    parse_public_url(location, Some(base))
}

async fn exchange(
    io: Pin<Box<dyn Io>>,
    request: Request<Empty<Bytes>>,
) -> Option<(hyper::Response<Incoming>, Connection)> {
    let (mut sender, connection) = hyper::client::conn::http1::handshake(FuturesIo::new(io))
        .await
        .ok()?;
    let mut connection = connection.boxed().fuse();
    let response = alongside(&mut connection, async {
        sender.send_request(request).await.ok()
    })
    .await?;
    Some((response, connection))
}

/// Runs `work` while polling the connection it waits on, which reports its own failure.
async fn alongside<T>(
    connection: &mut Connection,
    work: impl Future<Output = Option<T>>,
) -> Option<T> {
    match select(pin!(work), connection).await {
        Either::Left((value, _)) => value,
        Either::Right((_, work)) => work.await,
    }
}

async fn read_body(mut body: Incoming, limit: usize) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    while out.len() < limit {
        let Some(frame) = body.frame().await else {
            break;
        };
        if let Ok(data) = frame.ok()?.into_data() {
            out.extend_from_slice(&data);
        }
    }
    out.truncate(limit);
    Some(out)
}

impl TunnelFetch {
    #[must_use]
    pub fn new(relay: Url, ticket: String, user_agent: String) -> Self {
        let roots = RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        let tls = ClientConfig::builder_with_provider(Arc::new(ring::default_provider()))
            .with_safe_default_protocol_versions()
            .ok()
            .map(|builder| builder.with_root_certificates(roots).with_no_client_auth())
            .map(|config| TlsConnector::from(Arc::new(config)));
        Self(Arc::new(Inner {
            relay,
            ticket,
            user_agent,
            tls,
        }))
    }

    async fn connect(&self, host: &str, port: u16) -> Option<Socket> {
        let mut url = self.0.relay.clone();
        url.query_pairs_mut()
            .append_pair("host", host)
            .append_pair("port", &port.to_string());
        socket::connect(&url, [PROTOCOL, &self.0.ticket]).await
    }

    async fn open(&self, url: &Url) -> Option<Pin<Box<dyn Io>>> {
        let host = url.host_str()?;
        let tcp = self.connect(host, url.port_or_known_default()?).await?;
        if url.scheme() != "https" {
            return Some(Box::pin(tcp));
        }
        let name = ServerName::try_from(host.to_owned()).ok()?;
        let tls = Box::pin(self.0.tls.as_ref()?.connect(name, tcp))
            .await
            .ok()?;
        Some(Box::pin(tls))
    }

    async fn request(&self, url: &Url, accept: &str) -> Result<TunnelResponse, FetchError> {
        let mut url = parse_public_url(url.as_str(), None).ok_or(FetchError::Network)?;
        for _ in 0..=MAX_REDIRECTS {
            if !matches!(url.port_or_known_default(), Some(80 | 443)) {
                break;
            }
            let request = request(&url, &self.0.user_agent, accept).ok_or(FetchError::Network)?;
            let io = self.open(&url).await.ok_or(FetchError::Network)?;
            let (response, connection) = exchange(io, request).await.ok_or(FetchError::Network)?;
            let status = response.status();
            if is_redirect(status) {
                url = location(&response, &url).ok_or(FetchError::Network)?;
            } else if status.is_success() {
                return Ok(TunnelResponse {
                    url,
                    response,
                    connection,
                });
            } else {
                return Err(FetchError::Status(status.as_u16()));
            }
        }
        Err(FetchError::Network)
    }
}

async fn within<T>(future: impl Future<Output = Option<T>>) -> Option<T> {
    match select(pin!(future), pin!(socket::sleep(TIMEOUT))).await {
        Either::Left((value, _)) => value,
        Either::Right(_) => None,
    }
}

impl Fetch for TunnelFetch {
    type Response = TunnelResponse;

    async fn get(&self, url: &Url, accept: &'static str) -> Result<TunnelResponse, FetchError> {
        match select(
            Box::pin(self.request(url, accept)),
            pin!(socket::sleep(TIMEOUT)),
        )
        .await
        {
            Either::Left((response, _)) => response,
            Either::Right(_) => Err(FetchError::Timeout),
        }
    }
}

impl Response for TunnelResponse {
    fn url(&self) -> Url {
        self.url.clone()
    }

    fn header(&self, name: &str) -> Option<String> {
        let value = self.response.headers().get(name)?.to_str().ok()?;
        Some(value.to_owned())
    }

    async fn body(mut self, limit: usize) -> Option<Vec<u8>> {
        let body = read_body(self.response.into_body(), limit);
        within(alongside(&mut self.connection, body)).await
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::pin::Pin;
    use std::task::{Context, Poll, Waker};

    use futures_util::io::{AsyncRead, AsyncWrite, Cursor};
    use url::Url;

    use super::{alongside, exchange, location, read_body, request};

    /// Sends its reply once it has been written to, as a server answers a request.
    struct Server {
        reply: Cursor<Vec<u8>>,
        asked: bool,
        reader: Option<Waker>,
    }

    impl Server {
        fn new(reply: impl Into<Vec<u8>>) -> Pin<Box<Self>> {
            Box::pin(Self {
                reply: Cursor::new(reply.into()),
                asked: false,
                reader: None,
            })
        }
    }

    impl AsyncRead for Server {
        fn poll_read(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut [u8],
        ) -> Poll<io::Result<usize>> {
            if !self.asked {
                self.reader = Some(cx.waker().clone());
                return Poll::Pending;
            }
            Pin::new(&mut self.reply).poll_read(cx, buf)
        }
    }

    impl AsyncWrite for Server {
        fn poll_write(
            mut self: Pin<&mut Self>,
            _: &mut Context<'_>,
            buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            self.asked = true;
            if let Some(reader) = self.reader.take() {
                reader.wake();
            }
            Poll::Ready(Ok(buf.len()))
        }

        fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }

        fn poll_close(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

    async fn answer(reply: &[u8], limit: usize) -> Option<(u16, Vec<u8>)> {
        let url = Url::parse("https://example.com/").ok()?;
        let (response, mut connection) =
            exchange(Server::new(reply), request(&url, "Agent/1", "text/html")?).await?;
        let status = response.status().as_u16();
        let body = alongside(&mut connection, read_body(response.into_body(), limit)).await?;
        Some((status, body))
    }

    #[tokio::test]
    async fn reads_a_content_length_body() {
        assert_eq!(
            answer(
                b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhelloEXTRA",
                100
            )
            .await,
            Some((200, b"hello".to_vec()))
        );
    }

    #[tokio::test]
    async fn rejects_a_truncated_content_length_body() {
        assert_eq!(
            answer(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nhello", 100).await,
            None
        );
    }

    #[tokio::test]
    async fn reads_a_chunked_body() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4;ext=1\r\nWiki\r\n6\r\npedia \r\nA\r\nin chunks.\r\n0\r\nX-Trailer: 1\r\n\r\n";
        assert_eq!(
            answer(raw, 100).await,
            Some((200, b"Wikipedia in chunks.".to_vec()))
        );
    }

    #[tokio::test]
    async fn rejects_a_malformed_chunk_size() {
        assert_eq!(
            answer(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\nhi\r\n0\r\n\r\n",
                100
            )
            .await,
            None
        );
    }

    #[tokio::test]
    async fn reads_a_body_delimited_by_close() {
        assert_eq!(
            answer(b"HTTP/1.0 200 OK\r\n\r\nuntil the end", 100).await,
            Some((200, b"until the end".to_vec()))
        );
    }

    #[tokio::test]
    async fn stops_at_the_limit() {
        for raw in [
            &b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\n0123456789"[..],
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\na\r\n0123456789\r\n0\r\n\r\n",
            b"HTTP/1.1 200 OK\r\n\r\n0123456789",
        ] {
            assert_eq!(answer(raw, 4).await, Some((200, b"0123".to_vec())));
        }
    }

    #[tokio::test]
    async fn has_no_body_for_no_content() {
        assert_eq!(
            answer(b"HTTP/1.1 204 No Content\r\n\r\n", 100).await,
            Some((204, Vec::new()))
        );
    }

    #[tokio::test]
    async fn refuses_something_that_is_not_http() {
        assert_eq!(answer(b"SSH-2.0-OpenSSH\r\n\r\n", 100).await, None);
    }

    #[tokio::test]
    async fn resolves_a_location_against_the_request() {
        let Ok(base) = Url::parse("https://news.example/a/post?x=1") else {
            return;
        };
        for (target, expected) in [
            ("/cover.png", Some("https://news.example/cover.png")),
            ("next", Some("https://news.example/a/next")),
            ("//cdn.example/x", Some("https://cdn.example/x")),
            ("http://other.example/y", Some("http://other.example/y")),
            ("http://localhost/admin", None),
            ("http://10.0.0.1/", None),
            ("ftp://files.example/", None),
        ] {
            let raw =
                format!("HTTP/1.1 302 Found\r\nLocation: {target}\r\nContent-Length: 0\r\n\r\n");
            let response = match request(&base, "Agent/1", "text/html") {
                Some(request) => exchange(Server::new(raw), request).await,
                None => None,
            };
            assert_eq!(
                response
                    .and_then(|(response, _)| location(&response, &base))
                    .map(String::from)
                    .as_deref(),
                expected,
                "{target}"
            );
        }
    }

    #[test]
    fn writes_the_request() {
        let url = Url::parse("https://example.com:8443/a%20b?q=1#frag").ok();
        let request = url.and_then(|url| request(&url, "Agent/1", "text/html"));
        assert_eq!(
            request.as_ref().map(|request| request.uri().to_string()),
            Some("/a%20b?q=1".to_owned())
        );
        let header = |name| request.as_ref()?.headers().get(name)?.to_str().ok();
        assert_eq!(header("host"), Some("example.com:8443"));
        assert_eq!(header("user-agent"), Some("Agent/1"));
        assert_eq!(header("accept"), Some("text/html"));
        assert_eq!(header("accept-encoding"), Some("identity"));
        assert_eq!(header("connection"), Some("close"));
    }
}
