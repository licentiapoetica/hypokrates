use std::future::Future;

use tokio::sync::watch;

/// Crawling stops while the network is metered.
pub(crate) struct CrawlNetwork(watch::Sender<bool>);

impl Default for CrawlNetwork {
    fn default() -> Self {
        Self(watch::Sender::new(true))
    }
}

impl CrawlNetwork {
    pub(crate) fn set_unmetered(&self, unmetered: bool) {
        self.0.send_replace(unmetered);
    }

    pub(crate) fn allows_crawl(&self) -> bool {
        *self.0.borrow()
    }

    pub(crate) async fn run<F: Future>(&self, request: F) -> Option<F::Output> {
        let mut unmetered = self.0.subscribe();
        tokio::select! {
            biased;
            _ = unmetered.wait_for(|unmetered| !unmetered) => None,
            result = request => Some(result),
        }
    }
}
