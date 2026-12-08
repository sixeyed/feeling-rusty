//! Stretch 1: the price board over the lanes, which every lane reads.

use crate::PriceTable;

/// The price board over the lanes, which every lane reads.
#[derive(Debug)]
pub struct PriceBoard {
    build: fn() -> PriceTable,
}

impl PriceBoard {
    /// A board whose price table `build` makes.
    pub fn new(build: fn() -> PriceTable) -> PriceBoard {
        PriceBoard { build }
    }

    /// The price for `class`, from a price table built for this call.
    pub fn price(&self, class: &str) -> Option<u64> {
        let table = (self.build)();
        table.price(class)
    }
}
