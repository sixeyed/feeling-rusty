//! Stretch 2: one standard price table for the whole program, built the
//! first time anything reads it.

use crate::{PriceTable, TARIFF};
use std::sync::LazyLock;

/// The standard tariff's price table, read from [`TARIFF`] on first use.
pub static STANDARD_PRICES: LazyLock<PriceTable> = LazyLock::new(|| PriceTable::parse(TARIFF));

/// The standard price table: the same one, every call, from every thread.
pub fn standard_prices() -> &'static PriceTable {
    &STANDARD_PRICES
}
