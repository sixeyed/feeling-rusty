//! Stretch 1: a price board that builds its price table once, the first
//! time any lane asks for it.

use crate::PriceTable;
use std::sync::OnceLock;

/// The price board over the lanes, which every lane reads.
#[derive(Debug)]
pub struct PriceBoard {
    build: fn() -> PriceTable,
    table: OnceLock<PriceTable>,
}

impl PriceBoard {
    /// A board whose price table `build` will make. Nothing is built yet.
    pub fn new(build: fn() -> PriceTable) -> PriceBoard {
        PriceBoard {
            build,
            table: OnceLock::new(),
        }
    }

    /// The board's price table, built by the first call from any thread.
    pub fn table(&self) -> &PriceTable {
        self.table.get_or_init(self.build)
    }

    /// The price for `class`, from the board's table.
    pub fn price(&self, class: &str) -> Option<u64> {
        self.table().price(class)
    }
}
