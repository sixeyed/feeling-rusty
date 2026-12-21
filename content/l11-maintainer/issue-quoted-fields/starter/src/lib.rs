//! # sepval
//!
//! A small, dependency-free reader and writer for delimiter-separated text:
//! CSV, TSV and their relatives.
//!
//! ```
//! let records = sepval::parse_str("name,note\nAna,\"likes \"\"strong\"\" tea\"\n").unwrap();
//! assert_eq!(records[1].get(1), Some("likes \"strong\" tea"));
//! ```
//!
//! The pieces:
//!
//! - [`Reader`] pulls records out of anything that implements [`std::io::Read`].
//! - [`Writer`] writes records, quoting fields only when it has to.
//! - [`Dialect`] says what the delimiter and quote characters are.
//! - [`Record`] is one parsed row.

mod dialect;
mod error;
mod input;
mod reader;
mod record;
mod writer;

pub use dialect::Dialect;
pub use error::{Error, SyntaxError};
pub use reader::{Reader, DEFAULT_CAPACITY};
pub use record::Record;
pub use writer::Writer;

/// Parses a whole string with the default (CSV) dialect.
pub fn parse_str(text: &str) -> Result<Vec<Record>, Error> {
    parse_str_with(text, Dialect::default())
}

/// Parses a whole string with the given dialect.
pub fn parse_str_with(text: &str, dialect: Dialect) -> Result<Vec<Record>, Error> {
    Reader::with_dialect(text.as_bytes(), dialect).collect()
}
