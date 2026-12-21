#![allow(dead_code)]

//! Helpers for the tests. Every test runs on tokio's paused clock, so the
//! times here are exact and no test waits in real time.

use std::future::Future;
use std::time::Duration;

use l9_taxi_rank::{Rank, Taxi};
use tokio::sync::mpsc;
use tokio::time::{sleep, sleep_until, timeout, Instant};

/// `n` seconds.
pub fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// The taxi with the call sign `call_sign`.
pub fn taxi(call_sign: &str) -> Taxi {
    Taxi::new(call_sign)
}

/// On a task of its own, waits `after` and then puts the taxi `call_sign`
/// on the rank.
pub fn arrives_after(rank: &Rank, after: Duration, call_sign: &str) {
    let rank = rank.clone();
    let taxi = Taxi::new(call_sign);
    tokio::spawn(async move {
        sleep(after).await;
        rank.arrive(taxi);
    });
}

/// Awaits `future`, and fails the test if it hasn't finished within an hour
/// on the paused clock, which is no time at all in real time.
pub async fn within_an_hour<F: Future>(waiting_for: &str, future: F) -> F::Output {
    match timeout(secs(3600), future).await {
        Ok(output) => output,
        Err(_) => panic!("still waiting after an hour for {waiting_for}"),
    }
}

/// A phone line whose caller sends each message in `script` at its time, in
/// seconds from now, and hangs up, which closes the line, at `closes_at`.
pub fn phone_line(script: &[(u64, &str)], closes_at: u64) -> mpsc::Receiver<String> {
    let (phone, line) = mpsc::channel(16);
    let start = Instant::now();
    let script: Vec<(u64, String)> = script
        .iter()
        .map(|(at, text)| (*at, text.to_string()))
        .collect();
    tokio::spawn(async move {
        for (at, text) in script {
            sleep_until(start + secs(at)).await;
            if phone.send(text).await.is_err() {
                return;
            }
        }
        sleep_until(start + secs(closes_at)).await;
    });
    line
}
