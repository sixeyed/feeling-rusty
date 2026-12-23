//! The yard: every car on the premises, with a ticket for each and a record
//! of what's been washed and paid for. Every booking shares it.

use std::sync::Arc;

use tokio::sync::Mutex;

use crate::{wash, Booking, Receipt};

/// A car that's been washed, with the ticket it was given on the way in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    pub ticket: u32,
    pub plate: String,
}

#[derive(Debug, Default)]
struct Yard {
    last_ticket: u32,
    in_the_wash: Vec<(u32, String)>,
    finished: Vec<Finished>,
    takings: u32,
}

/// The car wash's front office. Clones share one yard.
#[derive(Debug, Clone, Default)]
pub struct CarWash {
    yard: Arc<Mutex<Yard>>,
}

impl CarWash {
    /// A car wash with an empty yard, whose first ticket will be 1.
    pub fn new() -> CarWash {
        CarWash::default()
    }

    /// Gives the car the next ticket, washes it, and records it as finished
    /// with the takings. Returns the ticket and the receipt.
    pub async fn wash(&self, booking: Booking) -> (u32, Receipt) {
        let ticket = {
            let mut yard = self.yard.lock().await;
            yard.last_ticket += 1;
            let ticket = yard.last_ticket;
            yard.in_the_wash.push((ticket, booking.plate.clone()));
            ticket
        };

        let receipt = wash(booking).await;

        let mut yard = self.yard.lock().await;
        yard.in_the_wash.retain(|(t, _)| *t != ticket);
        yard.takings += receipt.pence;
        yard.finished.push(Finished {
            ticket,
            plate: receipt.plate.clone(),
        });
        (ticket, receipt)
    }

    /// The plates of the cars in the wash now, in ticket order.
    pub async fn in_the_wash(&self) -> Vec<String> {
        let yard = self.yard.lock().await;
        yard.in_the_wash
            .iter()
            .map(|(_, plate)| plate.clone())
            .collect()
    }

    /// The cars that have been washed, in the order they finished.
    pub async fn finished(&self) -> Vec<Finished> {
        self.yard.lock().await.finished.clone()
    }

    /// The total taken for the cars that have finished, in pence.
    pub async fn takings(&self) -> u32 {
        self.yard.lock().await.takings
    }
}
