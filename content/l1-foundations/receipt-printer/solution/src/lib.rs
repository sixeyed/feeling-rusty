//! Receipt printer: formats a shop receipt as plain text.
//!
//! Prices are whole pence, so 1250 means 12.50.

/// Width of the name column, in characters.
const NAME_WIDTH: usize = 20;
/// Width of the price column, in characters.
const PRICE_WIDTH: usize = 8;
/// Width of a whole receipt line.
const LINE_WIDTH: usize = NAME_WIDTH + PRICE_WIDTH;

/// Formats a price in pence as pounds and pence, e.g. 1250 becomes "12.50".
pub fn format_price(pence: u32) -> String {
    format!("{}.{:02}", pence / 100, pence % 100)
}

/// Formats one receipt line: the name on the left, the price on the right.
///
/// The line is always 28 characters wide. Names longer than the name column
/// are cut short so the prices stay lined up.
pub fn format_line(name: &str, pence: u32) -> String {
    let price = format_price(pence);
    format!("{name:<NAME_WIDTH$.NAME_WIDTH$}{price:>PRICE_WIDTH$}")
}

/// Formats a whole receipt: a header with the shop name, a line per item,
/// a rule, and the total. Every line ends with a newline.
pub fn format_receipt(shop: &str, items: &[(&str, u32)]) -> String {
    let title = format!(" {shop} ");
    let mut receipt = format!("{title:=^LINE_WIDTH$}\n");
    let mut total = 0;
    for (name, pence) in items {
        receipt.push_str(&format_line(name, *pence));
        receipt.push('\n');
        total += pence;
    }
    receipt.push_str(&"-".repeat(LINE_WIDTH));
    receipt.push('\n');
    receipt.push_str(&format_line("TOTAL", total));
    receipt.push('\n');
    receipt
}

/// The price in pence of goods sold by weight, rounded to the nearest penny.
pub fn weighed_price(kilos: f64, pence_per_kilo: u32) -> u32 {
    (kilos * f64::from(pence_per_kilo)).round() as u32
}

/// Formats a receipt line for goods sold by weight, e.g. "Carrots 1.150kg"
/// on the left and the price for that weight on the right.
pub fn format_weighed_line(name: &str, kilos: f64, pence_per_kilo: u32) -> String {
    let label = format!("{name} {kilos:.3}kg");
    format_line(&label, weighed_price(kilos, pence_per_kilo))
}

/// Formats an item for the till's audit log, e.g. `item="Oat milk" pence=185`.
///
/// The name is written in debug form, so quotes and control characters in it
/// are escaped and the log stays one item per line.
pub fn audit_line(name: &str, pence: u32) -> String {
    format!("item={name:?} pence={pence}")
}
