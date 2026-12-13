//! Reading one line of an order, such as `250 flyers`.

use super::{OrderError, MAX_COPIES};
use crate::Product;

/// One job: a number of copies of one product, from 1 to 5000.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Job {
    product: Product,
    copies: u32,
}

impl Job {
    /// A job for `copies` of `product`, as long as the press can run it:
    /// at least one copy, and no more than 5000.
    pub fn new(product: Product, copies: u32) -> Result<Job, OrderError> {
        if copies == 0 {
            return Err(OrderError::NoCopies);
        }
        if copies > MAX_COPIES {
            return Err(OrderError::TooMany(copies));
        }
        Ok(Job { product, copies })
    }

    /// What the job prints.
    pub fn product(&self) -> Product {
        self.product
    }

    /// How many copies the job prints.
    pub fn copies(&self) -> u32 {
        self.copies
    }
}

/// Reads a line such as `250 flyers`: a number of copies, then a product,
/// in any case, singular or plural.
pub fn parse_line(line: &str) -> Result<Job, OrderError> {
    let mut words = line.split_whitespace();
    let count = words.next().ok_or(OrderError::MissingProduct)?;
    let copies = count
        .parse()
        .map_err(|_| OrderError::BadCount(count.to_string()))?;
    let name = words.collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(OrderError::MissingProduct);
    }
    match parse_product(&name) {
        Some(product) => Job::new(product, copies),
        None => Err(OrderError::UnknownProduct(name)),
    }
}

/// The product a customer means by `name`, if the shop prints it.
fn parse_product(name: &str) -> Option<Product> {
    match name.to_lowercase().as_str() {
        "business card" | "business cards" => Some(Product::BusinessCards),
        "flyer" | "flyers" => Some(Product::Flyers),
        "poster" | "posters" => Some(Product::Posters),
        _ => None,
    }
}
