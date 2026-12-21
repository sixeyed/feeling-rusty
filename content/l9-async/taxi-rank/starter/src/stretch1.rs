//! Bookings a customer can cancel.

use std::time::Duration;

use tokio::sync::oneshot;
use tokio::sync::oneshot::error::TryRecvError;

use crate::{wait_for_taxi, Rank, Taxi};

/// How a booking ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// A taxi came, and the customer took it.
    Picked(Taxi),
    /// The customer cancelled, or hung up, before a taxi came.
    Cancelled,
    /// The customer's patience ran out first.
    GaveUp,
}

/// Waits for a taxi for one customer, until whichever comes first: a taxi,
/// the customer cancelling, or the customer's patience running out.
///
/// The customer cancels by sending `()` on the other end of `cancel`, or by
/// hanging up, which drops it. Either way the booking ends at once, and any
/// taxi that comes later stays on the rank.
pub async fn book(rank: &Rank, patience: Duration, mut cancel: oneshot::Receiver<()>) -> Outcome {
    let outcome = match wait_for_taxi(rank, patience).await {
        Some(taxi) => Outcome::Picked(taxi),
        None => Outcome::GaveUp,
    };

    // Did the customer cancel while we were waiting?
    match cancel.try_recv() {
        Err(TryRecvError::Empty) => outcome,
        _ => {
            if let Outcome::Picked(taxi) = outcome {
                // Too late for this customer: put the taxi back.
                rank.arrive(taxi);
            }
            Outcome::Cancelled
        }
    }
}
