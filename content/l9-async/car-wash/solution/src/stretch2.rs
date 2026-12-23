//! The gantry: the big machine in bay 1 that rolls over the car. Its driver
//! comes from the manufacturer, and it's synchronous: `Gantry::wash` blocks
//! the thread it runs on until the car is done.

use crate::{Booking, Step};

/// What the gantry hands back when the car is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GantryLog {
    pub plate: String,
    /// The steps the gantry ran, in order.
    pub steps: Vec<Step>,
}

/// What the gantry calls before each step: it doesn't move until this
/// returns.
type AllClear = Box<dyn FnMut(&str, Step) + Send>;

/// The gantry in bay 1.
pub struct Gantry {
    all_clear: AllClear,
}

impl Gantry {
    /// A gantry that, before each step, calls `all_clear` with the car's
    /// plate and the step, and doesn't move until it returns.
    pub fn new(all_clear: impl FnMut(&str, Step) + Send + 'static) -> Gantry {
        Gantry {
            all_clear: Box::new(all_clear),
        }
    }

    /// Runs the car's programme. This blocks the thread until every step has
    /// had the all-clear and run.
    pub fn wash(&mut self, booking: &Booking) -> GantryLog {
        let mut steps = Vec::new();
        for step in booking.programme.steps() {
            (self.all_clear)(&booking.plate, step);
            steps.push(step);
        }
        GantryLog {
            plate: booking.plate.clone(),
            steps,
        }
    }
}

/// Washes the car in the gantry, and gives the gantry back with its log, so
/// the next car can use it.
pub async fn wash_in_gantry(mut gantry: Gantry, booking: Booking) -> (Gantry, GantryLog) {
    tokio::task::spawn_blocking(move || {
        let log = gantry.wash(&booking);
        (gantry, log)
    })
    .await
    .expect("the gantry stopped part way through a wash")
}
