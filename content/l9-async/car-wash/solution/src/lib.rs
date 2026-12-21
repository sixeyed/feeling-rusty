//! Car wash: the booking system for Spotless, the car wash behind the petrol
//! station on Wakefield Road.
//!
//! Every car that's booked in goes to a bay of its own and runs through its
//! programme's steps one after another. Each booking is a task on the
//! runtime, so the bays all work at once.

#![deny(clippy::await_holding_lock)]

use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::{sleep, Instant};

/// One step of a wash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Soak,
    Foam,
    Brush,
    Rinse,
    Wax,
    Dry,
}

impl Step {
    /// How long the step takes.
    pub fn duration(self) -> Duration {
        let minutes = match self {
            Step::Soak | Step::Rinse => 2,
            Step::Foam | Step::Wax | Step::Dry => 3,
            Step::Brush => 4,
        };
        Duration::from_secs(minutes * 60)
    }
}

/// What the customer pays for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Programme {
    Quick,
    Standard,
    Works,
}

impl Programme {
    /// The programme's steps, in the order the bay runs them.
    pub fn steps(self) -> Vec<Step> {
        match self {
            Programme::Quick => vec![Step::Soak, Step::Rinse, Step::Dry],
            Programme::Standard => {
                vec![Step::Soak, Step::Foam, Step::Brush, Step::Rinse, Step::Dry]
            }
            Programme::Works => vec![
                Step::Soak,
                Step::Foam,
                Step::Brush,
                Step::Rinse,
                Step::Wax,
                Step::Dry,
            ],
        }
    }

    /// The price, in pence.
    pub fn price(self) -> u32 {
        match self {
            Programme::Quick => 400,
            Programme::Standard => 700,
            Programme::Works => 1000,
        }
    }
}

/// A car booked in for a wash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Booking {
    /// The car's number plate, such as "YD71 KMB".
    pub plate: String,
    pub programme: Programme,
}

impl Booking {
    /// A booking for the car with the plate `plate`.
    pub fn new(plate: &str, programme: Programme) -> Booking {
        Booking {
            plate: plate.to_string(),
            programme,
        }
    }
}

/// What the customer gets when their car is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub plate: String,
    /// The price paid, in pence.
    pub pence: u32,
    /// The steps the car went through, in order.
    pub steps: Vec<Step>,
    pub started: Instant,
    pub finished: Instant,
}

/// Washes one car: runs its programme's steps one after another, and writes
/// the receipt.
pub async fn wash(booking: Booking) -> Receipt {
    let started = Instant::now();
    let steps = booking.programme.steps();
    for step in &steps {
        sleep(step.duration()).await;
    }
    Receipt {
        plate: booking.plate,
        pence: booking.programme.price(),
        steps,
        started,
        finished: Instant::now(),
    }
}

/// Sends the car to a bay of its own: its wash runs on a task, which starts
/// at once.
pub fn take_booking(booking: Booking) -> JoinHandle<Receipt> {
    tokio::spawn(wash(booking))
}

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;
