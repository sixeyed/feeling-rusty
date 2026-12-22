//! Checking every endpoint, again and again, in the background.

use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;
use tokio::sync::Semaphore;
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::{interval, MissedTickBehavior};
use tokio_util::sync::CancellationToken;

use crate::{check, Board, Endpoint};

/// Checks a list of endpoints on a schedule and records what it finds on a
/// [`Board`].
#[derive(Debug, Clone)]
pub struct Checker {
    client: Client,
    endpoints: Arc<[Endpoint]>,
    every: Duration,
    max_concurrent: usize,
    stop: CancellationToken,
}

impl Checker {
    /// A checker for `endpoints` that checks every 30 seconds, all at once,
    /// until its task is aborted.
    pub fn new(client: Client, endpoints: Vec<Endpoint>) -> Checker {
        Checker {
            client,
            endpoints: endpoints.into(),
            every: Duration::from_secs(30),
            max_concurrent: Semaphore::MAX_PERMITS,
            stop: CancellationToken::new(),
        }
    }

    /// Starts a round of checks every `interval`.
    pub fn every(mut self, interval: Duration) -> Checker {
        self.every = interval;
        self
    }

    /// Allows at most `limit` checks in flight at once. Zero is treated as one.
    pub fn max_concurrent(mut self, limit: usize) -> Checker {
        self.max_concurrent = limit.clamp(1, Semaphore::MAX_PERMITS);
        self
    }

    /// Stops the checker's task once `stop` is cancelled, dropping any checks
    /// in flight.
    pub fn stop_on(mut self, stop: CancellationToken) -> Checker {
        self.stop = stop;
        self
    }

    /// Checks every endpoint once, at most `max_concurrent` at a time, and
    /// records each result on `board` as it comes in.
    pub async fn check_all(&self, board: &Board) {
        let slots = Arc::new(Semaphore::new(self.max_concurrent));
        let mut checks = JoinSet::new();
        for endpoint in self.endpoints.iter() {
            let endpoint = endpoint.clone();
            let client = self.client.clone();
            let board = board.clone();
            let slots = Arc::clone(&slots);
            checks.spawn(async move {
                let _slot = slots
                    .acquire()
                    .await
                    .expect("the semaphore is never closed");
                board.record(check(&client, &endpoint).await);
            });
        }
        while let Some(done) = checks.join_next().await {
            if let Err(error) = done {
                if error.is_panic() {
                    std::panic::resume_unwind(error.into_panic());
                }
            }
        }
    }

    /// Spawns a task that checks every endpoint at once, and again every
    /// `every`, until `stop` is cancelled.
    pub fn spawn(self, board: Board) -> JoinHandle<()> {
        tokio::spawn(async move {
            let mut rounds = interval(self.every);
            rounds.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tokio::select! {
                    () = self.stop.cancelled() => break,
                    () = async {
                        rounds.tick().await;
                        self.check_all(&board).await;
                    } => {}
                }
            }
        })
    }
}
