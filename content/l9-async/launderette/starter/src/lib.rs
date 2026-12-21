//! Launderette: washing machines that run on tokio's clock.
//!
//! A wash is an async function that sleeps for as long as its programme
//! takes. On its own it does nothing until something awaits it; the stages
//! build up from one wash at a time to many machines running at once.

use std::time::Duration;

use tokio::time::Instant;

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
        todo!("how long does {self:?} take?")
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
}

/// Runs one load through a machine.
///
/// # Panics
///
/// Panics if the load weighs nothing: the counter never sells a ticket for
/// an empty load, so one here is a bug in the program.
pub async fn wash(load: &Load) -> Result<Washed, WashError> {
    todo!("wash ticket {}", load.ticket)
}

/// Washes the loads one after another in a single machine, in the order
/// given. A load that goes off balance doesn't stop the ones after it.
pub async fn wash_in_turn(loads: &[Load]) -> Vec<Result<Washed, WashError>> {
    todo!("wash {} loads, one after another", loads.len())
}
