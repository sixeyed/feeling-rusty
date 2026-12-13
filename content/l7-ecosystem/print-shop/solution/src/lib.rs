//! Quotes for a print shop: business cards, flyers and posters.
//!
//! The shop's website sends an order with one job on each line, and
//! [`quote_order`] sends back the quote to show the customer.

pub mod orders;
pub mod pricing;

pub use orders::basket::Basket;
pub use orders::line::{parse_line, Job};
pub use orders::OrderError;
pub use pricing::{quote, Quote};

/// Something the shop prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Product {
    BusinessCards,
    Flyers,
    Posters,
}

impl Product {
    /// The product's name, as a quote shows it.
    pub fn name(self) -> &'static str {
        match self {
            Product::BusinessCards => "Business cards",
            Product::Flyers => "Flyers",
            Product::Posters => "Posters",
        }
    }
}

/// Quotes a whole order, one job on each line, and returns the text to show
/// the customer: a line for each job, then delivery and the total. Blank
/// lines are skipped.
pub fn quote_order(order: &str) -> Result<String, OrderError> {
    let mut basket = Basket::new();
    for line in order.lines().filter(|line| !line.trim().is_empty()) {
        basket.add_line(line)?;
    }
    if basket.is_empty() {
        return Err(OrderError::EmptyOrder);
    }
    Ok(basket.summary())
}
