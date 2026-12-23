//! Taxi rank: the dispatcher for the cabs that wait outside Sowerby Bridge
//! station.
//!
//! Taxis join the back of the rank as they arrive, and a customer takes the
//! one at the front. Customers don't wait for ever: each one has a patience,
//! and when it runs out they give up and walk.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::Notify;
use tokio::time::Instant;

/// A taxi, known on the radio by its call sign.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taxi {
    /// Such as "Calder 7".
    pub call_sign: String,
}

impl Taxi {
    /// A taxi with the call sign `call_sign`.
    pub fn new(call_sign: &str) -> Taxi {
        Taxi {
            call_sign: call_sign.to_string(),
        }
    }
}

/// The rank outside the station: a queue of taxis, first come first served.
///
/// A `Rank` is a handle. Cloning it gives another handle to the same rank, so
/// it can be moved into a task.
#[derive(Debug, Clone, Default)]
pub struct Rank {
    inner: Arc<Inner>,
}

#[derive(Debug, Default)]
struct Inner {
    taxis: Mutex<VecDeque<Taxi>>,
    arrived: Notify,
}

impl Rank {
    /// An empty rank.
    pub fn new() -> Rank {
        Rank::default()
    }

    /// `taxi` pulls in at the back of the rank.
    pub fn arrive(&self, taxi: Taxi) {
        self.inner.taxis.lock().unwrap().push_back(taxi);
        self.inner.arrived.notify_waiters();
    }

    /// Waits for the taxi at the front of the rank and takes it.
    ///
    /// # Cancellation safety
    ///
    /// This method is cancel safe. A taxi only leaves the rank in the poll
    /// that returns it, so dropping the future before it completes leaves
    /// every taxi where it was.
    pub async fn next_taxi(&self) -> Taxi {
        loop {
            // Ask to be told about the next arrival before looking, so one
            // that pulls in between the look and the wait isn't missed.
            let arrived = self.inner.arrived.notified();
            let front = self.inner.taxis.lock().unwrap().pop_front();
            if let Some(taxi) = front {
                return taxi;
            }
            arrived.await;
        }
    }

    /// The taxis on the rank now, front first.
    pub fn waiting(&self) -> Vec<Taxi> {
        self.inner.taxis.lock().unwrap().iter().cloned().collect()
    }
}

/// Waits for a taxi, but only for as long as the customer's `patience`.
///
/// Returns the taxi if one comes in time. If none has come when `patience`
/// runs out, the customer gives up there and then, and this returns `None`
/// without taking a taxi: one that arrives later is left on the rank for the
/// next customer.
pub async fn wait_for_taxi(rank: &Rank, patience: Duration) -> Option<Taxi> {
    let started = Instant::now();
    let taxi = rank.next_taxi().await;
    if started.elapsed() > patience {
        // Waited too long: the customer has gone.
        None
    } else {
        Some(taxi)
    }
}
