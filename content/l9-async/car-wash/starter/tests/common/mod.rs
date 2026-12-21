#![allow(dead_code)]

//! Helpers shared by the tests. The tests with a wait in them run on tokio's
//! paused clock, so the times here are exact and no test waits in real time.

use std::future::Future;
use std::time::Duration;

use tokio::time::timeout;

/// `n` minutes.
pub fn minutes(n: u64) -> Duration {
    Duration::from_secs(n * 60)
}

/// `n` seconds.
pub fn seconds(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// Awaits `future`, and fails the test if it hasn't finished within two
/// hours on the paused clock, which is no time at all in real time.
pub async fn within_two_hours<F: Future>(waiting_for: &str, future: F) -> F::Output {
    match timeout(minutes(120), future).await {
        Ok(output) => output,
        Err(_) => panic!("still waiting after two hours for {waiting_for}"),
    }
}
