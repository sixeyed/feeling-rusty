//! Bookings a customer can cancel.

use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::sleep;

use crate::{Rank, Taxi};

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
pub async fn book(rank: &Rank, patience: Duration, cancel: oneshot::Receiver<()>) -> Outcome {
    tokio::select! {
        taxi = rank.next_taxi() => Outcome::Picked(taxi),
        _ = cancel => Outcome::Cancelled,
        () = sleep(patience) => Outcome::GaveUp,
    }
}
