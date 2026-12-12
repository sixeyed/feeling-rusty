//! The error type shared by every module.

use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// Everything that can go wrong in the inventory tool.
///
/// Messages are written for the person at the terminal: lower case, no
/// trailing full stop, and enough context to act on.
#[derive(Debug, Error)]
pub enum InventoryError {
    /// The command line could not be understood.
    #[error("{0}")]
    Usage(String),

    /// A command named a SKU that is not in the inventory.
    #[error("no item with SKU {0}")]
    UnknownSku(String),

    /// `add` was given a SKU that is already taken.
    #[error("an item with SKU {0} already exists")]
    DuplicateSku(String),

    /// `ship` asked for more units than there are.
    #[error("cannot ship {requested} x {sku}: {}", in_stock(*.available))]
    InsufficientStock {
        sku: String,
        requested: u32,
        available: u32,
    },

    /// The inventory file could not be read or written.
    #[error("could not access {}: {source}", .path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    /// The inventory file was read but is not valid inventory JSON.
    #[error("{} is not a valid inventory file: {source}", .path.display())]
    Format {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
}

/// How much is left, for a message: "only 40 in stock", or "none in stock".
fn in_stock(available: u32) -> String {
    match available {
        0 => "none in stock".to_string(),
        n => format!("only {n} in stock"),
    }
}

/// Shorthand used throughout the crate.
pub type Result<T> = std::result::Result<T, InventoryError>;
