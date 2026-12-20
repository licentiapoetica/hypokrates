use reqwest::Client;
use sable_link_preview::{ReqwestFetch, ScrapeOptions, parse_public_url, scrape};
use url::Url;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url_arg = std::env::args().nth(1).expect("no url given");

    let url = parse_public_url(&url_arg, None).expect("url parse failed");

    let client =
        Client::builder().user_agent("Sable/0.0.0+testing (link preview; +https://sable.moe)");

    let reqwest = ReqwestFetch::new(client).expect("making http client failed");

    let options = ScrapeOptions {
        klipy_api_key: std::env::var("KLIPY_API_KEY").ok(),
    };
    let preview = scrape(&reqwest, &url, &options).await?;

    println!(
        "{}",
        serde_json::to_string_pretty(&preview.to_matrix(Url::to_string))?
    );

    Ok(())
}
