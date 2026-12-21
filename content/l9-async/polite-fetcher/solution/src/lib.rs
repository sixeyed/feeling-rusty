//! Polite fetcher: fetch many URLs at once without hammering anyone.
//!
//! There is no real network here. The caller passes in a `fetch` function
//! that turns a URL into a future, and the `Fetcher` decides when to call it,
//! how many calls run at once, how long to wait and when to give up.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::{JoinError, JoinSet};
use tokio::time::{sleep, timeout};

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
///
/// Configure it with the builder methods, then call
/// [`fetch_all`](Fetcher::fetch_all) or [`fetch_until`](Fetcher::fetch_until).
#[derive(Debug, Clone)]
pub struct Fetcher {
    max_concurrent: usize,
    timeout: Option<Duration>,
    retries: u32,
    backoff: Duration,
}

impl Default for Fetcher {
    fn default() -> Self {
        Fetcher {
            max_concurrent: Semaphore::MAX_PERMITS,
            timeout: None,
            retries: 0,
            backoff: Duration::ZERO,
        }
    }
}

impl Fetcher {
    /// Creates a fetcher with no limits.
    pub fn new() -> Self {
        Self::default()
    }

    /// Allows at most `limit` requests in flight at once. Zero is treated as one.
    pub fn max_concurrent(mut self, limit: usize) -> Self {
        self.max_concurrent = limit.clamp(1, Semaphore::MAX_PERMITS);
        self
    }

    /// Gives each attempt at most `limit` to answer.
    pub fn timeout(mut self, limit: Duration) -> Self {
        self.timeout = Some(limit);
        self
    }

    /// Retries a failed attempt up to `max_retries` more times, sleeping
    /// `backoff` before the first retry and twice as long before each one
    /// after that.
    pub fn retries(mut self, max_retries: u32, backoff: Duration) -> Self {
        self.retries = max_retries;
        self.backoff = backoff;
        self
    }

    /// Fetches every URL concurrently and returns one outcome per URL, in the
    /// same order as `urls`.
    pub async fn fetch_all<F, Fut>(&self, urls: &[&str], fetch: F) -> Vec<Outcome>
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String, FetchError>> + Send + 'static,
    {
        self.fetch_until(urls, fetch, std::future::pending()).await
    }

    /// Like [`fetch_all`](Fetcher::fetch_all), but stops as soon as `shutdown`
    /// completes. URLs that had not finished by then are reported as
    /// [`FetchError::Cancelled`] and their requests are dropped.
    pub async fn fetch_until<F, Fut, S>(&self, urls: &[&str], fetch: F, shutdown: S) -> Vec<Outcome>
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String, FetchError>> + Send + 'static,
        S: Future<Output = ()>,
    {
        let fetch = Arc::new(fetch);
        let slots = Arc::new(Semaphore::new(self.max_concurrent));

        let mut tasks = JoinSet::new();
        for (index, url) in urls.iter().enumerate() {
            let fetcher = self.clone();
            let fetch = Arc::clone(&fetch);
            let slots = Arc::clone(&slots);
            let url = url.to_string();
            tasks.spawn(async move {
                let result = fetcher.fetch_with_retries(&url, &*fetch, &slots).await;
                (index, result)
            });
        }

        let mut results: Vec<Option<Result<String, FetchError>>> = vec![None; urls.len()];
        let mut record = |joined: Result<(usize, Result<String, FetchError>), JoinError>| {
            match joined {
                Ok((index, result)) => results[index] = Some(result),
                // A panic in the fetch function is a bug: pass it on.
                Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
                // Aborted by us; the slot stays empty and becomes `Cancelled`.
                Err(_) => {}
            }
        };

        tokio::pin!(shutdown);
        loop {
            tokio::select! {
                joined = tasks.join_next() => match joined {
                    Some(joined) => record(joined),
                    None => break,
                },
                () = &mut shutdown => {
                    tasks.abort_all();
                    // Aborting is a request. Wait until every task has really
                    // stopped, keeping any result that was already in.
                    while let Some(joined) = tasks.join_next().await {
                        record(joined);
                    }
                    break;
                }
            }
        }

        urls.iter()
            .zip(results)
            .map(|(url, result)| Outcome {
                url: url.to_string(),
                result: result.unwrap_or(Err(FetchError::Cancelled)),
            })
            .collect()
    }

    /// Attempts one URL until it succeeds or the retries run out.
    async fn fetch_with_retries<F, Fut>(
        &self,
        url: &str,
        fetch: &F,
        slots: &Semaphore,
    ) -> Result<String, FetchError>
    where
        F: Fn(String) -> Fut,
        Fut: Future<Output = Result<String, FetchError>>,
    {
        let mut retries_left = self.retries;
        let mut pause = self.backoff;
        loop {
            match self.attempt(url, fetch, slots).await {
                Err(_) if retries_left > 0 => {
                    retries_left -= 1;
                    sleep(pause).await;
                    pause = pause.saturating_mul(2);
                }
                done => return done,
            }
        }
    }

    /// Makes one request, holding a concurrency slot only while it is in flight.
    async fn attempt<F, Fut>(
        &self,
        url: &str,
        fetch: &F,
        slots: &Semaphore,
    ) -> Result<String, FetchError>
    where
        F: Fn(String) -> Fut,
        Fut: Future<Output = Result<String, FetchError>>,
    {
        let _slot = slots
            .acquire()
            .await
            .expect("the semaphore is never closed");
        let request = fetch(url.to_string());
        match self.timeout {
            Some(limit) => timeout(limit, request)
                .await
                .unwrap_or(Err(FetchError::Timeout)),
            None => request.await,
        }
    }
}
