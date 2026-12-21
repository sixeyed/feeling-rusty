#![allow(dead_code)]

//! A pretend server for the tests. No sockets: a "request" is a future that
//! sleeps on tokio's clock and then answers.
//!
//! The URL says how the server behaves:
//!
//! - `ok/<ms>`: answers `Ok("body of ok/<ms>")` after `<ms>` milliseconds.
//! - `fail/<ms>`: answers `Err(FetchError::Failed(..))` after `<ms>` milliseconds.
//! - `flaky/<n>/<ms>`: the first `<n>` requests fail, later ones succeed; each takes `<ms>`.
//!
//! Anything after a `#` is ignored by the server, so `ok/100#a` and `ok/100#b`
//! are two different URLs that behave the same way.

use l9_polite_fetcher::FetchError;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::Instant;

pub type Reply = Pin<Box<dyn Future<Output = Result<String, FetchError>> + Send>>;

#[derive(Default)]
struct Counters {
    in_flight: AtomicUsize,
    max_in_flight: AtomicUsize,
    completed: AtomicUsize,
    calls: Mutex<HashMap<String, u32>>,
}

/// Counts a request as in flight until it is dropped, finished or not.
struct InFlight(Arc<Counters>);

impl InFlight {
    fn start(counters: &Arc<Counters>) -> InFlight {
        let now = counters.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        counters.max_in_flight.fetch_max(now, Ordering::SeqCst);
        InFlight(Arc::clone(counters))
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        self.0.in_flight.fetch_sub(1, Ordering::SeqCst);
    }
}

#[derive(Clone, Default)]
pub struct FakeServer {
    counters: Arc<Counters>,
}

impl FakeServer {
    pub fn new() -> FakeServer {
        FakeServer::default()
    }

    /// The function to hand to the fetcher.
    pub fn fetch(&self) -> impl Fn(String) -> Reply + Send + Sync + 'static {
        let counters = Arc::clone(&self.counters);
        move |url: String| -> Reply {
            let counters = Arc::clone(&counters);
            Box::pin(async move {
                let _in_flight = InFlight::start(&counters);
                let call = {
                    let mut calls = counters.calls.lock().unwrap();
                    let count = calls.entry(url.clone()).or_insert(0);
                    *count += 1;
                    *count
                };

                let route = url.split('#').next().unwrap_or_default();
                let parts: Vec<&str> = route.split('/').collect();
                let millis = |text: &str| Duration::from_millis(text.parse().expect("ms"));
                let (delay, succeeds) = match parts.as_slice() {
                    ["ok", ms] => (millis(ms), true),
                    ["fail", ms] => (millis(ms), false),
                    ["flaky", failures, ms] => {
                        (millis(ms), call > failures.parse::<u32>().expect("count"))
                    }
                    _ => panic!("the fake server has no route for {url}"),
                };
                if !delay.is_zero() {
                    tokio::time::sleep(delay).await;
                }

                counters.completed.fetch_add(1, Ordering::SeqCst);
                if succeeds {
                    Ok(format!("body of {url}"))
                } else {
                    Err(FetchError::Failed(format!("{url} is broken")))
                }
            })
        }
    }

    /// How many times `url` has been requested.
    pub fn calls(&self, url: &str) -> u32 {
        self.counters
            .calls
            .lock()
            .unwrap()
            .get(url)
            .copied()
            .unwrap_or(0)
    }

    /// How many requests have been made in total.
    pub fn total_calls(&self) -> u32 {
        self.counters.calls.lock().unwrap().values().sum()
    }

    /// The most requests that were ever running at the same moment.
    pub fn max_in_flight(&self) -> usize {
        self.counters.max_in_flight.load(Ordering::SeqCst)
    }

    /// Requests running right now.
    pub fn in_flight(&self) -> usize {
        self.counters.in_flight.load(Ordering::SeqCst)
    }

    /// Requests that ran all the way to an answer (not cancelled or timed out).
    pub fn completed(&self) -> usize {
        self.counters.completed.load(Ordering::SeqCst)
    }
}

/// What a successful fetch of `url` returns.
pub fn body(url: &str) -> Result<String, FetchError> {
    Ok(format!("body of {url}"))
}

/// What a failed fetch of `url` returns.
pub fn broken(url: &str) -> Result<String, FetchError> {
    Err(FetchError::Failed(format!("{url} is broken")))
}

/// Milliseconds on tokio's (paused) clock since `start`.
pub fn millis_since(start: Instant) -> u128 {
    start.elapsed().as_millis()
}

pub fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// Awaits `future`, and fails the test if it hasn't finished within an hour
/// on the paused clock, which is no time at all in real time.
pub async fn within_an_hour<F: Future>(waiting_for: &str, future: F) -> F::Output {
    match tokio::time::timeout(Duration::from_secs(3600), future).await {
        Ok(output) => output,
        Err(_) => panic!("still waiting after an hour for {waiting_for} to return"),
    }
}
