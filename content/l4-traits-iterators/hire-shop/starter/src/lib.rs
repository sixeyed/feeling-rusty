//! A tool hire shop. Ladders, drills and vans are different types, and the
//! `Hire` trait says what it takes for something to be hired out.
//!
//! Prices are in whole pounds.

/// Something the shop can hire out.
pub trait Hire {
    /// The price for one day's hire.
    fn daily_rate(&self) -> u32;
}

/// A ladder, measured in whole metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Ladder {
    pub length_m: u32,
}

impl Hire for Ladder {
    fn daily_rate(&self) -> u32 {
        todo!("price a {} m ladder by its length", self.length_m)
    }
}

/// A drill: a plain one, or a hammer drill for masonry.
#[derive(Debug, Clone, PartialEq)]
pub struct Drill {
    pub hammer: bool,
}

impl Hire for Drill {
    fn daily_rate(&self) -> u32 {
        todo!("price a drill (hammer: {})", self.hammer)
    }
}
