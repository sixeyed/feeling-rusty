//! A tool hire shop. Ladders, drills and vans are different types, and the
//! `Hire` trait says what it takes for something to be hired out.
//!
//! Prices are in whole pounds.

use std::fmt;

/// Something the shop can hire out.
pub trait Hire {
    /// The price for one day's hire.
    fn daily_rate(&self) -> u32;

    /// The price for `days` days' hire. Every full week is charged as five
    /// days, and any days left over at the daily rate.
    fn quote(&self, days: u32) -> u32 {
        let charged_days = days / 7 * 5 + days % 7;
        charged_days * self.daily_rate()
    }
}

/// A ladder, measured in whole metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Ladder {
    pub length_m: u32,
}

impl Hire for Ladder {
    fn daily_rate(&self) -> u32 {
        if self.length_m <= 3 {
            8
        } else if self.length_m <= 6 {
            12
        } else {
            18
        }
    }
}

impl fmt::Display for Ladder {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} m ladder", self.length_m)
    }
}

/// A drill: a plain one, or a hammer drill for masonry.
#[derive(Debug, Clone, PartialEq)]
pub struct Drill {
    pub hammer: bool,
}

impl Hire for Drill {
    fn daily_rate(&self) -> u32 {
        if self.hammer {
            14
        } else {
            9
        }
    }
}

impl fmt::Display for Drill {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.hammer {
            write!(f, "hammer drill")
        } else {
            write!(f, "drill")
        }
    }
}

/// A van, by the number of seats in the cab.
#[derive(Debug, Clone, PartialEq)]
pub struct Van {
    pub seats: u32,
}

impl Hire for Van {
    fn daily_rate(&self) -> u32 {
        if self.seats <= 3 {
            45
        } else {
            60
        }
    }

    /// Vans don't get the weekly deal, and every hire pays a £25 insurance fee.
    fn quote(&self, days: u32) -> u32 {
        days * self.daily_rate() + 25
    }
}

impl fmt::Display for Van {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}-seat van", self.seats)
    }
}

/// One line of an invoice: what was hired, for how long, and the price.
pub fn invoice<T: Hire + fmt::Display>(item: &T, days: u32) -> String {
    let unit = if days == 1 { "day" } else { "days" };
    format!("{item} for {days} {unit}: £{}", item.quote(days))
}

/// Which of two items costs more to hire for `days` days, by name. A tie goes
/// to the first.
pub fn dearer<A, B>(a: &A, b: &B, days: u32) -> String
where
    A: Hire + fmt::Display,
    B: Hire + fmt::Display,
{
    if b.quote(days) > a.quote(days) {
        b.to_string()
    } else {
        a.to_string()
    }
}

/// A group of items of the same type.
#[derive(Debug)]
pub struct Fleet<T> {
    items: Vec<T>,
}

impl<T> Fleet<T> {
    /// An empty fleet.
    pub fn new() -> Self {
        Fleet { items: Vec::new() }
    }

    /// Adds an item to the fleet.
    pub fn add(&mut self, item: T) {
        self.items.push(item);
    }

    /// How many items are in the fleet.
    pub fn count(&self) -> usize {
        self.items.len()
    }
}

impl<T> Default for Fleet<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Fleet<T>
where
    T: Hire,
{
    /// The price of hiring every item in the fleet for `days` days.
    pub fn total_quote(&self, days: u32) -> u32 {
        let mut total = 0;
        for item in &self.items {
            total += item.quote(days);
        }
        total
    }

    /// The item with the lowest daily rate. A tie goes to the one added first.
    pub fn cheapest(&self) -> Option<&T> {
        let mut best = self.items.first()?;
        for item in &self.items {
            if item.daily_rate() < best.daily_rate() {
                best = item;
            }
        }
        Some(best)
    }
}
