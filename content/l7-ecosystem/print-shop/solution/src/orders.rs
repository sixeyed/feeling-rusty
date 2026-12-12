//! Orders: reading one line of an order, and a basket of jobs.

pub mod basket;
pub mod line;

use std::fmt;

/// The most copies the press can run in one job.
const MAX_COPIES: u32 = 5000;

/// Why an order couldn't be quoted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderError {
    /// The order has no jobs in it.
    EmptyOrder,
    /// A line has no product after its number of copies.
    MissingProduct,
    /// A line doesn't start with a number of copies.
    BadCount(String),
    /// A line asks for something the shop doesn't print.
    UnknownProduct(String),
    /// A job asks for no copies.
    NoCopies,
    /// A job asks for more copies than the press can run.
    TooMany(u32),
}

impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            OrderError::EmptyOrder => write!(f, "the order has no jobs in it"),
            OrderError::MissingProduct => {
                write!(f, "every line needs a number of copies and a product")
            }
            OrderError::BadCount(count) => write!(f, "\"{count}\" isn't a number of copies"),
            OrderError::UnknownProduct(name) => write!(f, "the shop doesn't print {name}"),
            OrderError::NoCopies => write!(f, "a job needs at least one copy"),
            OrderError::TooMany(copies) => write!(
                f,
                "the press can't run {copies} copies: the most is {MAX_COPIES}"
            ),
        }
    }
}

impl std::error::Error for OrderError {}
