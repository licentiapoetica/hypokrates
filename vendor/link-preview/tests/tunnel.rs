#![cfg(feature = "tunnel")]

use std::error::Error;

use sable_link_preview::{Fetch, Response, ScrapeOptions, TunnelFetch, scrape};
use url::Url;

type Outcome = Result<(), Box<dyn Error>>;

const USER_AGENT: &str = "Sable/0.0.0+testing (link preview; +https://sable.moe)";

fn relay() -> Result<TunnelFetch, Box<dyn Error>> {
    Ok(TunnelFetch::new(
        Url::parse(&std::env::var("TUNNEL_RELAY")?)?,
        std::env::var("TUNNEL_TICKET")?,
        USER_AGENT.to_owned(),
    ))
}

#[tokio::test]
#[ignore = "needs TUNNEL_RELAY, TUNNEL_TICKET and network"]
async fn whole_pages_arrive_every_time() -> Outcome {
    let fetch = relay()?;
    let page = Url::parse("https://github.com/SableClient")?;
    for round in 0..20 {
        let response = fetch.get(&page, "text/html").await?;
        let body = response
            .body(4 * 1024 * 1024)
            .await
            .ok_or("the body was cut short")?;
        assert!(body.ends_with(b"</html>\n"), "round {round} lost its tail");
    }
    Ok(())
}

#[tokio::test]
#[ignore = "needs TUNNEL_RELAY, TUNNEL_TICKET and network"]
async fn scrapes_a_preview_through_the_relay() -> Outcome {
    let fetch = relay()?;
    let url = Url::parse("https://github.com/SableClient")?;
    let preview = scrape(&fetch, &url, &ScrapeOptions::default()).await?;
    assert!(preview.tags.contains_key("og:title"));
    Ok(())
}

#[tokio::test]
#[ignore = "needs TUNNEL_RELAY, TUNNEL_TICKET and network"]
async fn a_name_that_resolves_to_a_local_address_gets_nothing() -> Outcome {
    let fetch = relay()?;
    for local in ["http://localtest.me/", "http://localhost/"] {
        assert!(
            fetch.get(&Url::parse(local)?, "text/html").await.is_err(),
            "{local}"
        );
    }
    Ok(())
}

#[tokio::test]
#[ignore = "needs TUNNEL_RELAY and network"]
async fn a_bad_ticket_gets_nothing() -> Outcome {
    let fetch = TunnelFetch::new(
        Url::parse(&std::env::var("TUNNEL_RELAY")?)?,
        "not.a.ticket".to_owned(),
        USER_AGENT.to_owned(),
    );
    assert!(
        fetch
            .get(&Url::parse("https://example.com/")?, "text/html")
            .await
            .is_err()
    );
    Ok(())
}

#[tokio::test]
async fn fails_closed_when_the_relay_is_unreachable() -> Outcome {
    let fetch = TunnelFetch::new(
        Url::parse("ws://127.0.0.1:1/")?,
        "test".to_owned(),
        USER_AGENT.to_owned(),
    );
    assert!(
        fetch
            .get(&Url::parse("https://example.com/")?, "text/html")
            .await
            .is_err()
    );
    Ok(())
}
