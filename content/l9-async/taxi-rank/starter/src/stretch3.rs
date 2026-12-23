//! The booking office: one task for each booking, and a way to tell them
//! all to stop.

use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::stretch1::Outcome;
use crate::Rank;

/// How one booking ended, and whose it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub name: String,
    pub outcome: Outcome,
}

/// The booking office. Each booking waits for a taxi on a task of its own.
pub struct Office {
    rank: Rank,
    shutdown: CancellationToken,
    bookings: Vec<(String, JoinHandle<Outcome>)>,
}

impl Office {
    /// An office that sends customers to `rank`, and closes when `shutdown`
    /// is cancelled.
    pub fn new(rank: Rank, shutdown: CancellationToken) -> Office {
        Office {
            rank,
            shutdown,
            bookings: Vec::new(),
        }
    }

    /// Starts a booking for `name`, on a task of its own, which waits for a
    /// taxi for up to `patience`.
    ///
    /// Returns the customer's token. Cancelling it cancels this booking and
    /// no other. When the office shuts down, every booking still waiting is
    /// cancelled at once, and so is its customer's token, so they know.
    pub fn book(&mut self, name: &str, patience: Duration) -> CancellationToken {
        let token = self.shutdown.clone();
        let rank = self.rank.clone();
        let booking = token.clone();
        let task = tokio::spawn(async move {
            match timeout(patience, rank.next_taxi()).await {
                Ok(taxi) if booking.is_cancelled() => {
                    // Too late for this customer: put the taxi back.
                    rank.arrive(taxi);
                    Outcome::Cancelled
                }
                Ok(taxi) => Outcome::Picked(taxi),
                Err(_) if booking.is_cancelled() => Outcome::Cancelled,
                Err(_) => Outcome::GaveUp,
            }
        });
        self.bookings.push((name.to_string(), task));
        token
    }

    /// Waits for every booking to end, and returns how each one did, in the
    /// order they were made.
    pub async fn finish(self) -> Vec<Ticket> {
        let mut tickets = Vec::new();
        for (name, task) in self.bookings {
            let outcome = task.await.expect("a booking's task panicked");
            tickets.push(Ticket { name, outcome });
        }
        tickets
    }
}
