//! Stretch 2: the standard price table, which the whole program uses.

use crate::{PriceTable, TARIFF};

/// The standard price table, read from [`TARIFF`] for this call.
pub fn standard_prices() -> PriceTable {
    PriceTable::parse(TARIFF)
}
