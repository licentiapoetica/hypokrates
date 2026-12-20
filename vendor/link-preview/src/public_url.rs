use std::net::IpAddr;

use url::{Host, Url};

#[must_use]
pub fn parse_public_url(value: &str, base: Option<&Url>) -> Option<Url> {
    let url = Url::options().base_url(base).parse(value).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let Some(Host::Domain(host)) = url.host() else {
        return None;
    };
    let host = host.to_ascii_lowercase();
    if !host.contains('.')
        || host
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'.')
    {
        return None;
    }
    let local = host == "localhost"
        || [".localhost", ".local", ".internal", ".home.arpa"]
            .iter()
            .any(|suffix| host.ends_with(suffix));
    (!local).then_some(url)
}

#[must_use]
pub fn is_public_address(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [first, second, ..] = ip.octets();
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.is_broadcast()
                || ip.is_documentation()
                || first == 0
                || first >= 240
                || (first == 100 && second & 0xc0 == 64))
        }
        IpAddr::V6(ip) => {
            if let Some(mapped) = ip.to_ipv4_mapped() {
                return is_public_address(mapped.into());
            }
            let [first, ..] = ip.segments();
            !(ip.is_loopback()
                || ip.is_unspecified()
                || first & 0xfe00 == 0xfc00
                || first & 0xffc0 == 0xfe80)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{is_public_address, parse_public_url};

    #[test]
    fn keeps_only_public_http_urls() {
        for refused in [
            "ftp://files.example/a",
            "http://localhost/",
            "http://10.0.0.1/",
            "http://[::1]/",
            "http://printer.local/",
            "http://router.home.arpa/",
            "http://intranet/",
            "not a url",
        ] {
            assert!(parse_public_url(refused, None).is_none(), "{refused}");
        }
        assert_eq!(
            parse_public_url(
                "/cover.png",
                url::Url::parse("https://news.example/post").ok().as_ref()
            )
            .map(String::from)
            .as_deref(),
            Some("https://news.example/cover.png")
        );
    }

    #[test]
    fn refuses_local_and_private_addresses() {
        for local in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:192.168.1.1",
        ] {
            assert!(
                !is_public_address(
                    local
                        .parse()
                        .unwrap_or(std::net::Ipv4Addr::LOCALHOST.into())
                ),
                "{local}"
            );
        }
        for public in ["1.1.1.1", "2606:4700:4700::1111"] {
            assert!(
                is_public_address(
                    public
                        .parse()
                        .unwrap_or(std::net::Ipv4Addr::LOCALHOST.into())
                ),
                "{public}"
            );
        }
    }
}
