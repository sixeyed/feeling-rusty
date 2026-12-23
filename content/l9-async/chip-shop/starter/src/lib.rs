//! The Golden Plaice: a chip shop whose counter and fryer talk through
//! tokio's channels.
//!
//! Orders go from the counter to the fryer down a channel with room for only
//! so many. The stages add an answer for each order, a board and
//! announcements that everyone can read, and closing time.

use std::time::Duration;

use tokio::time::Instant;

/// Something on the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dish {
    /// 4 minutes in the fryer.
    Chips,
    /// 3 minutes.
    Sausage,
    /// 6 minutes.
    Cod,
    /// 7 minutes.
    Haddock,
}

impl Dish {
    /// How long the dish takes in the fryer.
    pub fn frying_time(self) -> Duration {
        todo!("how long does {self:?} take to fry?")
    }
}

/// An order as the counter writes it down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub ticket: u32,
    pub dish: Dish,
}

/// An order that has come out of the fryer, and when, by tokio's clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cooked {
    pub ticket: u32,
    pub dish: Dish,
    pub ready: Instant,
}

/// Why the counter couldn't pass an order on. Either way the order comes
/// back, so nothing is lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The queue for the fryer is full.
    QueueFull(Order),
    /// The fryer has gone, so nobody will ever take the order.
    Closed(Order),
}

/// The counter's end of the order line. Clones share the one line, so any
/// number of people can serve at the counter.
#[derive(Debug, Clone)]
pub struct Counter {
    // your fields
}

/// The fryer's end of the order line. There is only ever one.
#[derive(Debug)]
pub struct Fryer {
    // your fields
}

/// Opens an order line from the counter to the fryer, with room for `queue`
/// orders waiting.
///
/// # Panics
///
/// Panics if `queue` is 0, as `mpsc::channel` does.
pub fn open(queue: usize) -> (Counter, Fryer) {
    todo!("open an order line with room for {queue} orders")
}

impl Counter {
    /// Passes an order to the fryer, waiting for room in the queue if it's
    /// full.
    pub async fn place(&self, order: Order) -> Result<(), Refused> {
        todo!("pass {order:?} to the fryer, waiting for room")
    }

    /// Passes an order to the fryer if there's room in the queue now, and
    /// hands it back if there isn't.
    pub fn try_place(&self, order: Order) -> Result<(), Refused> {
        todo!("pass {order:?} to the fryer if there's room, or hand it back")
    }
}

impl Fryer {
    /// Waits for the next order in the queue and fries it. `None` once
    /// every `Counter` has gone and the queue is empty.
    pub async fn fry_next(&mut self) -> Option<Cooked> {
        todo!("take the next order from the queue and fry it")
    }
}
