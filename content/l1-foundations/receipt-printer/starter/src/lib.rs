//! Receipt printer: formats a shop receipt as plain text.
//!
//! Prices are whole pence, so 1250 means 12.50.

/// Formats a price in pence as pounds and pence, e.g. 1250 becomes "12.50".
pub fn format_price(pence: u32) -> String {
    todo!("format {pence} pence as pounds and pence")
}

/// Formats one receipt line: the name on the left, the price on the right.
pub fn format_line(name: &str, pence: u32) -> String {
    todo!("format a 28-character line for {name:?} costing {pence} pence")
}
