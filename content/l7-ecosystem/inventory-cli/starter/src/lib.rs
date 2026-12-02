//! A small stock-inventory tool.
//!
//! The crate is a library with a thin binary on top:
//!
//! - [`model`] holds the data types and the rules about stock.
//! - [`store`] loads and saves an inventory as JSON.
//! - [`cli`] turns command-line arguments into a [`cli::Command`] and runs it.
//! - [`error`] has the one error type everything returns.

pub mod cli;
pub mod error;
pub mod model;
pub mod store;

pub use error::{InventoryError, Result};
