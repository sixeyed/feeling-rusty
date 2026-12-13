//! Polite fetcher: fetch many URLs at once without hammering anyone.
//!
//! There is no real network here. The caller passes in a `fetch` function
//! that turns a URL into a future, and the `Fetcher` decides when to call it,
//! how many calls run at once, how long to wait and when to give up.

use std::future::Future;

/// Why a URL could not be fetched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    /// The fetch function reported a failure.
    Failed(String),
    /// The request took longer than the fetcher's timeout.
    Timeout,
    /// The fetcher was told to stop before this URL was done.
    Cancelled,
}

/// The result of fetching one URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub url: String,
    pub result: Result<String, FetchError>,
}

/// Fetches batches of URLs concurrently.
#[derive(Debug, Clone, Default)]
pub struct Fetcher {}

impl Fetcher {
    /// Creates a fetcher with no limits.
    pub fn new() -> Self {
        Self::default()
    }

    /// Fetches every URL concurrently and returns one outcome per URL, in the
    /// same order as `urls`.
    pub async fn fetch_all<F, Fut>(&self, urls: &[&str], fetch: F) -> Vec<Outcome>
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String, FetchError>> + Send + 'static,
    {
        let _ = fetch;
        todo!("fetch {} urls at the same time", urls.len())
    }
}
