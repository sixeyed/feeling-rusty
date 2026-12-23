//! Launderette: washing machines that run on tokio's clock.
//!
//! A wash is an async function that sleeps for as long as its programme
//! takes. On its own it does nothing until something awaits it; the stages
//! build up from one wash at a time to many machines running at once.

use std::any::Any;
use std::time::Duration;

use tokio::task::{JoinError, JoinSet};
use tokio::time::{sleep, Instant};

/// The most a machine takes, in kilograms.
pub const CAPACITY_KG: u32 = 8;

/// A wash programme, chosen on the machine's dial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Programme {
    /// 20 minutes.
    Quick,
    /// 30 minutes.
    Wool,
    /// 40 minutes.
    Cotton,
    /// 60 minutes.
    Towels,
}

impl Programme {
    /// How long the programme runs from start to finish.
    pub fn duration(self) -> Duration {
        let minutes = match self {
            Programme::Quick => 20,
            Programme::Wool => 30,
            Programme::Cotton => 40,
            Programme::Towels => 60,
        };
        Duration::from_secs(minutes * 60)
    }
}

/// One customer's load, as written on the ticket at the counter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Load {
    pub ticket: u32,
    pub programme: Programme,
    pub kilos: u32,
}

/// A load that came out clean, and when its wash ran by tokio's clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Washed {
    pub ticket: u32,
    pub started: Instant,
    pub finished: Instant,
}

/// Why a wash didn't come out clean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WashError {
    /// The load was over [`CAPACITY_KG`], and the drum went off balance
    /// halfway through the programme.
    OffBalance { ticket: u32 },
    /// The task running the wash panicked, with this message.
    Crashed(String),
}

/// Runs one load through a machine.
///
/// # Panics
///
/// Panics if the load weighs nothing: the counter never sells a ticket for
/// an empty load, so one here is a bug in the program.
pub async fn wash(load: &Load) -> Result<Washed, WashError> {
    assert!(load.kilos > 0, "ticket {} is an empty load", load.ticket);
    let started = Instant::now();
    if load.kilos > CAPACITY_KG {
        sleep(load.programme.duration() / 2).await;
        return Err(WashError::OffBalance {
            ticket: load.ticket,
        });
    }
    sleep(load.programme.duration()).await;
    Ok(Washed {
        ticket: load.ticket,
        started,
        finished: Instant::now(),
    })
}

/// Washes the loads one after another in a single machine, in the order
/// given. A load that goes off balance doesn't stop the ones after it.
pub async fn wash_in_turn(loads: &[Load]) -> Vec<Result<Washed, WashError>> {
    let mut results = Vec::with_capacity(loads.len());
    for load in loads {
        results.push(wash(load).await);
    }
    results
}

/// Washes two loads in two machines at the same time, and waits for both.
pub async fn wash_side_by_side(
    first: &Load,
    second: &Load,
) -> (Result<Washed, WashError>, Result<Washed, WashError>) {
    tokio::join!(wash(first), wash(second))
}

/// Washes two loads at the same time, but gives up on both as soon as
/// either goes off balance.
pub async fn wash_both(first: &Load, second: &Load) -> Result<(Washed, Washed), WashError> {
    tokio::try_join!(wash(first), wash(second))
}

/// Washes every load on a task of its own, all at once, and gives back the
/// results in the order of `loads`. A wash that panics comes back as
/// [`WashError::Crashed`] and leaves the others running.
pub async fn wash_on_tasks(loads: &[Load]) -> Vec<Result<Washed, WashError>> {
    let handles: Vec<_> = loads
        .iter()
        .map(|load| {
            let load = load.clone();
            tokio::spawn(async move { wash(&load).await })
        })
        .collect();

    let mut results = Vec::with_capacity(handles.len());
    for handle in handles {
        results.push(handle.await.unwrap_or_else(|error| Err(crashed(error))));
    }
    results
}

/// Turns the error from a task that didn't finish into a [`WashError`].
fn crashed(error: JoinError) -> WashError {
    let message = if error.is_panic() {
        panic_message(error.into_panic())
    } else {
        error.to_string()
    };
    WashError::Crashed(message)
}

/// The text a panic was raised with: a `String` when it was formatted, a
/// `&'static str` when it was a plain literal.
fn panic_message(payload: Box<dyn Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(message) => *message,
        Err(payload) => match payload.downcast::<&'static str>() {
            Ok(message) => message.to_string(),
            Err(_) => "the wash panicked".to_string(),
        },
    }
}

/// A launderette with as many machines as it has loads, which hands back
/// each wash as it finishes.
#[derive(Debug, Default)]
pub struct Launderette {
    washes: JoinSet<Result<Washed, WashError>>,
}

impl Launderette {
    /// Opens a launderette with nothing washing.
    pub fn new() -> Launderette {
        Launderette::default()
    }

    /// Puts a load in a machine of its own, where it starts at once.
    pub fn start(&mut self, load: Load) {
        self.washes.spawn(async move { wash(&load).await });
    }

    /// Waits for the next wash to finish and gives back its result, in the
    /// order they finish. `None` once every wash has been handed back or
    /// stopped.
    pub async fn next_finished(&mut self) -> Option<Result<Washed, WashError>> {
        while let Some(joined) = self.washes.join_next().await {
            match joined {
                Ok(result) => return Some(result),
                Err(error) if error.is_cancelled() => continue,
                Err(error) => return Some(Err(crashed(error))),
            }
        }
        None
    }

    /// Closing time: stops every wash that hasn't finished.
    pub fn close(&mut self) {
        self.washes.abort_all();
    }
}
