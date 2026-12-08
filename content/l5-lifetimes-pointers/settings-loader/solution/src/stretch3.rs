//! Stretch 3: a precise error at the edge of the crate, boxes inside it.

use std::error::Error;
use std::str::ParseBoolError;

use crate::{load, BadNumber, OutOfRange, Settings};

/// Everything that can go wrong reading settings, for callers outside the
/// crate to `match` on.
#[derive(Debug, Clone, PartialEq)]
pub enum LoadError {
    /// A number outside the range its setting allows.
    OutOfRange(OutOfRange),
    /// A value that should have been a number.
    BadNumber(BadNumber),
    /// A value that should have been `true` or `false`.
    BadFlag(ParseBoolError),
    /// Anything else, with its message.
    Other(String),
}

/// The boundary: a boxed error from inside the crate becomes a `LoadError`.
impl From<Box<dyn Error>> for LoadError {
    fn from(err: Box<dyn Error>) -> Self {
        let err = match err.downcast::<OutOfRange>() {
            Ok(range) => return LoadError::OutOfRange(*range),
            Err(err) => err,
        };
        let err = match err.downcast::<BadNumber>() {
            Ok(bad) => return LoadError::BadNumber(*bad),
            Err(err) => err,
        };
        match err.downcast::<ParseBoolError>() {
            Ok(bad) => LoadError::BadFlag(*bad),
            Err(err) => LoadError::Other(err.to_string()),
        }
    }
}

/// Reads settings from text: the crate's public way in.
pub fn read_settings(text: &str) -> Result<Settings, LoadError> {
    Ok(load(text)?)
}
