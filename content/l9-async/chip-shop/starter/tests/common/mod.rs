#![allow(dead_code)]

//! Helpers shared by the tests. Every test with a wait in it runs on tokio's
//! paused clock, so the times here are exact and no test waits in real time.

use std::future::Future;
use std::time::Duration;

use l9_chip_shop::{Dish, Order};
use tokio::time::timeout;

/// `n` minutes.
pub fn minutes(n: u64) -> Duration {
    Duration::from_secs(n * 60)
}

/// `n` seconds.
pub fn seconds(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// The order with this ticket and dish.
pub fn order(ticket: u32, dish: Dish) -> Order {
    Order { ticket, dish }
}

/// Awaits `future`, and fails the test if it hasn't finished within an hour
/// on the paused clock, which is no time at all in real time.
pub async fn within_an_hour<F: Future>(waiting_for: &str, future: F) -> F::Output {
    match timeout(minutes(60), future).await {
        Ok(output) => output,
        Err(_) => panic!("still waiting after an hour for {waiting_for}"),
    }
}
