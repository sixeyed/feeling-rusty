//! The dispatcher: bookings come in on the phone line, taxis come in to the
//! rank, and the dispatcher sends the front taxi to the oldest booking.

use std::collections::VecDeque;

use tokio::sync::mpsc;

use crate::{Rank, Taxi};

/// A customer waiting to be picked up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Booking {
    /// Who to ask for.
    pub name: String,
    /// Where to pick them up.
    pub pickup: String,
}

/// A taxi sent to a booking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub taxi: Taxi,
    pub booking: Booking,
}

/// What happened during a shift.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shift {
    /// Every taxi sent out, in the order they were sent.
    pub jobs: Vec<Job>,
    /// Bookings still waiting for a taxi when the line closed, oldest first.
    pub waiting: Vec<Booking>,
}

/// Runs the dispatcher for one shift, until the phone line closes.
///
/// Every call on the line is two messages, a name and then a pickup, and
/// becomes a booking at the back of the queue. Whenever a booking is waiting
/// and a taxi is on the rank, the taxi goes to the oldest booking. A taxi
/// that comes in with no booking waiting stays on the rank.
pub async fn dispatch(mut line: mpsc::Receiver<String>, rank: &Rank) -> Shift {
    let mut waiting = VecDeque::new();
    let mut jobs = Vec::new();
    // The name from a call whose pickup hasn't come yet. It lives here, not
    // inside a future `select!` might drop, so a taxi arriving mid-call
    // can't lose it.
    let mut name = None;

    loop {
        tokio::select! {
            message = line.recv() => match (message, name.take()) {
                (None, _) => break,
                (Some(first), None) => name = Some(first),
                (Some(pickup), Some(name)) => waiting.push_back(Booking { name, pickup }),
            },
            taxi = rank.next_taxi(), if !waiting.is_empty() => {
                let booking = waiting.pop_front().expect("a booking is waiting");
                jobs.push(Job { taxi, booking });
            }
        }
    }

    Shift {
        jobs,
        waiting: waiting.into(),
    }
}
