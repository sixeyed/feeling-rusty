//! Toll booth: the booth at the end of Fellgate bridge, where four lanes let
//! cars through at once, each lane on a thread of its own.
//!
//! The booth counts every car it lets through, and the price table at the
//! bottom of this file says what each class of vehicle pays.

use std::collections::HashMap;
use std::sync::Mutex;

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

/// The booth's count of cars, shared by every lane.
#[derive(Debug, Default)]
pub struct Booth {
    cars: Mutex<u64>,
}

impl Booth {
    /// A booth that hasn't let any cars through yet.
    pub fn new() -> Booth {
        Booth::default()
    }

    /// Lets one car through, and returns its receipt number: 1 for the
    /// day's first car, 2 for the second, and so on, whichever lane it's in.
    pub fn let_through(&self) -> u64 {
        let mut cars = self.cars.lock().unwrap();
        *cars += 1;
        *cars
    }

    /// How many cars the booth has let through so far.
    pub fn cars(&self) -> u64 {
        *self.cars.lock().unwrap()
    }
}

/// The booth's standard tariff: one vehicle class and its price in pence
/// on each line.
pub const TARIFF: &str = "motorbike 120\ncar 250\nvan 400\nlorry 900";

/// What each class of vehicle pays, in pence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceTable {
    prices: HashMap<String, u64>,
}

impl PriceTable {
    /// Reads a tariff like [`TARIFF`]. A line that isn't a class and a
    /// whole number of pence is skipped.
    pub fn parse(tariff: &str) -> PriceTable {
        let prices = tariff
            .lines()
            .filter_map(|line| {
                let (class, pence) = line.trim().split_once(' ')?;
                Some((class.to_string(), pence.trim().parse().ok()?))
            })
            .collect();
        PriceTable { prices }
    }

    /// The price for `class`, or `None` if the tariff doesn't have it.
    pub fn price(&self, class: &str) -> Option<u64> {
        self.prices.get(class).copied()
    }
}
