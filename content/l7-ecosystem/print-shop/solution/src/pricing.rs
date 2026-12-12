//! What a job costs.

use crate::Product;
use std::fmt;

/// A quote for one job. Every amount is in pence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote {
    pub product: Product,
    pub copies: u32,
    pub setup_pence: u32,
    pub printing_pence: u32,
    pub discount_pence: u32,
    pub total_pence: u32,
}

/// Quotes `copies` of `product`: a setup charge for the job, a price for
/// each copy, and a discount off the printing for long runs.
pub fn quote(product: Product, copies: u32) -> Quote {
    let setup_pence = setup_pence(product);
    let printing_pence = unit_pence(product) * copies;
    let discount_pence = printing_pence * discount_percent(copies) / 100;
    Quote {
        product,
        copies,
        setup_pence,
        printing_pence,
        discount_pence,
        total_pence: setup_pence + printing_pence - discount_pence,
    }
}

/// The charge for setting up the press, once per job.
fn setup_pence(product: Product) -> u32 {
    match product {
        Product::BusinessCards => 800,
        Product::Flyers => 1200,
        Product::Posters => 500,
    }
}

/// The price of one copy.
fn unit_pence(product: Product) -> u32 {
    match product {
        Product::BusinessCards => 4,
        Product::Flyers => 9,
        Product::Posters => 150,
    }
}

/// The discount off the printing: 10% from 500 copies, 15% from 1000.
fn discount_percent(copies: u32) -> u32 {
    match copies {
        0..=499 => 0,
        500..=999 => 10,
        _ => 15,
    }
}

impl fmt::Display for Quote {
    /// `Flyers x 250: £34.50`, with `(saved £4.50)` after it if there's a
    /// discount.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} x {}: {}",
            self.product.name(),
            self.copies,
            format_pence(self.total_pence)
        )?;
        if self.discount_pence > 0 {
            write!(f, " (saved {})", format_pence(self.discount_pence))?;
        }
        Ok(())
    }
}

/// Writes an amount in pence as pounds, such as `£34.50`.
pub(crate) fn format_pence(pence: u32) -> String {
    format!("£{}.{:02}", pence / 100, pence % 100)
}
