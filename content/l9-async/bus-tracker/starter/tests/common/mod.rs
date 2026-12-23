#![allow(dead_code)]

//! Helpers for the tests. Every test runs on tokio's paused clock, so the
//! times here are exact and no test waits in real time.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use l9_bus_tracker::{clock, Position};
use tokio::sync::mpsc;
use tokio::time::{sleep, sleep_until, timeout, Instant};

/// `n` seconds.
pub fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// Bus `bus` at `stop` at `hour`:`minute`, `late` minutes behind.
pub fn report(bus: u32, stop: &str, (hour, minute): (u32, u32), late: u32) -> Position {
    Position::new(bus, stop, clock(hour, minute), late)
}

/// Awaits `future`, and fails the test if it hasn't finished within an hour
/// on the paused clock, which is no time at all in real time.
pub async fn within_an_hour<F: Future>(waiting_for: &str, future: F) -> F::Output {
    match timeout(secs(3600), future).await {
        Ok(output) => output,
        Err(_) => panic!("still waiting after an hour for {waiting_for}"),
    }
}

/// A depot's feed: a task of its own sends each position in `script` at its
/// time, in seconds from now, and closes the channel at `closes_at`.
pub fn depot(script: &[(u64, Position)], closes_at: u64) -> mpsc::Receiver<Position> {
    start_depot(script, Some(closes_at))
}

/// A depot's feed that sends each position in `script` at its time, in
/// seconds from now, and then stays open for ever.
pub fn open_depot(script: &[(u64, Position)]) -> mpsc::Receiver<Position> {
    start_depot(script, None)
}

fn start_depot(script: &[(u64, Position)], closes_at: Option<u64>) -> mpsc::Receiver<Position> {
    let (sender, feed) = mpsc::channel(16);
    let start = Instant::now();
    let script = script.to_vec();
    tokio::spawn(async move {
        for (at, position) in script {
            sleep_until(start + secs(at)).await;
            if sender.send(position).await.is_err() {
                return;
            }
        }
        match closes_at {
            Some(closes_at) => sleep_until(start + secs(closes_at)).await,
            None => std::future::pending().await,
        }
    });
    feed
}

/// Counts route lookups: how many have started, how many are running now,
/// and the most that were ever running at once.
#[derive(Clone, Default)]
pub struct Gauge(Arc<Mutex<Counts>>);

#[derive(Default)]
struct Counts {
    started: usize,
    running: usize,
    most: usize,
}

impl Gauge {
    /// How many lookups have started.
    pub fn started(&self) -> usize {
        self.0.lock().unwrap().started
    }

    /// The most lookups that were ever running at once.
    pub fn most_at_once(&self) -> usize {
        self.0.lock().unwrap().most
    }

    /// A lookup that takes `seconds[bus]` seconds (or 10 for a bus not
    /// listed), counted by this gauge while it runs, and answers with route
    /// "R" followed by the fleet number, such as "R7" for bus 7.
    pub fn lookup(&self, seconds: &[(u32, u64)]) -> impl FnMut(u32) -> RouteLookup {
        let gauge = self.clone();
        let seconds: HashMap<u32, u64> = seconds.iter().copied().collect();
        move |bus| {
            let takes = secs(seconds.get(&bus).copied().unwrap_or(10));
            Box::pin(gauge.clone().run(bus, takes))
        }
    }

    async fn run(self, bus: u32, takes: Duration) -> String {
        {
            let mut counts = self.0.lock().unwrap();
            counts.started += 1;
            counts.running += 1;
            counts.most = counts.most.max(counts.running);
        }
        let _done = Done(self.clone());
        sleep(takes).await;
        format!("R{bus}")
    }
}

/// One route lookup, which does nothing until it's awaited.
pub type RouteLookup = Pin<Box<dyn Future<Output = String>>>;

/// Counts a lookup as no longer running when it's dropped, whether or not it
/// got to the end.
struct Done(Gauge);

impl Drop for Done {
    fn drop(&mut self) {
        self.0 .0.lock().unwrap().running -= 1;
    }
}
