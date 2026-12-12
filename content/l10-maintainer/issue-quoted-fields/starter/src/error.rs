//! Errors from reading delimited text.

use std::fmt;
use std::io;

/// What is wrong with the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxError {
    /// The input ended inside a quoted field.
    UnterminatedQuote,
    /// A closing quote was followed by something other than a delimiter or
    /// the end of the line.
    TextAfterQuote(char),
    /// A field is not valid UTF-8.
    InvalidUtf8,
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyntaxError::UnterminatedQuote => write!(f, "quoted field is never closed"),
            SyntaxError::TextAfterQuote(found) => {
                write!(f, "unexpected `{found}` after closing quote")
            }
            SyntaxError::InvalidUtf8 => write!(f, "field is not valid UTF-8"),
        }
    }
}

/// Anything that can stop a read.
#[derive(Debug)]
pub enum Error {
    /// The underlying reader failed.
    Io(io::Error),
    /// The text is malformed. `line` counts from 1.
    Syntax { line: u64, kind: SyntaxError },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(error) => write!(f, "read failed: {error}"),
            Error::Syntax { line, kind } => write!(f, "line {line}: {kind}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(error) => Some(error),
            Error::Syntax { .. } => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Error::Io(error)
    }
}
