//! What can be wrong with a timesheet.

use std::error::Error;
use std::fmt;

use crate::date::{Date, Weekday};
use crate::time::TimeOfDay;

/// What is wrong with a piece of a timesheet. [`ParseError`] adds the line
/// it is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    /// Text where a date should be that isn't written `YYYY-MM-DD`.
    InvalidDate(String),
    /// A date written correctly that isn't in the calendar, such as
    /// `2026-02-30`.
    NoSuchDate(String),
    /// Text after a date that isn't the name of a day.
    InvalidWeekday(String),
    /// A date line whose day name doesn't match its date.
    WrongWeekday {
        /// The date.
        date: Date,
        /// The day the line says it is.
        written: Weekday,
    },
    /// More on a date line than a date and its day name.
    TrailingText(String),
    /// Text where a time of day should be that isn't one.
    InvalidTime(String),
    /// The start of an entry that is neither a time range nor a duration.
    InvalidDuration(String),
    /// An entry with a duration of nothing at all.
    ZeroDuration,
    /// A time range that ends at or before its start.
    EndNotAfterStart {
        /// When the range starts.
        start: TimeOfDay,
        /// When it ends.
        end: TimeOfDay,
    },
    /// An entry with a time and nothing after it.
    MissingProject,
    /// A project or client name with characters a name can't have.
    InvalidProject(String),
    /// A tag with characters a tag can't have.
    InvalidTag(String),
    /// An entry before the first date line.
    EntryBeforeDate,
    /// Text that should be a date range and isn't.
    InvalidRange(String),
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorKind::InvalidDate(text) => {
                write!(f, "`{text}` is not a date: dates are written YYYY-MM-DD")
            }
            ErrorKind::NoSuchDate(text) => write!(f, "there is no such day as {text}"),
            ErrorKind::InvalidWeekday(text) => write!(f, "`{text}` is not a day of the week"),
            ErrorKind::WrongWeekday { date, written } => {
                write!(f, "{date} is a {}, not a {written}", date.weekday())
            }
            ErrorKind::TrailingText(text) => {
                write!(f, "`{text}` is not expected after a date and its day")
            }
            ErrorKind::InvalidTime(text) => write!(
                f,
                "`{text}` is not a time of day: times are written HH:MM, from 00:00 to 23:59"
            ),
            ErrorKind::InvalidDuration(text) => write!(
                f,
                "`{text}` is neither a time range such as 09:00-10:30 nor a duration such as 1h30m"
            ),
            ErrorKind::ZeroDuration => f.write_str("the entry has no time in it"),
            ErrorKind::EndNotAfterStart { start, end } => write!(
                f,
                "the entry ends at {end}, which is not after it starts at {start} \
                 (work past midnight is written as two entries)"
            ),
            ErrorKind::MissingProject => f.write_str("the entry has no project after its time"),
            ErrorKind::InvalidProject(text) => write!(
                f,
                "`{text}` is not a project: use lower-case letters, digits, `-` and `_`, \
                 as in `client/project`"
            ),
            ErrorKind::InvalidTag(text) => write!(
                f,
                "`{text}` is not a tag: write `#` and then lower-case letters, digits, `-` and `_`"
            ),
            ErrorKind::EntryBeforeDate => f.write_str("this entry has no date line above it"),
            ErrorKind::InvalidRange(text) => write!(
                f,
                "`{text}` is not a date range: write FROM..TO, as in 2026-11-02..2026-11-08"
            ),
        }
    }
}

impl Error for ErrorKind {}

/// A mistake in a timesheet, and the line it is on.
///
/// ```
/// use hourline_core::{ErrorKind, Timesheet};
///
/// let error = Timesheet::parse("2026-11-02\n1h\n").unwrap_err();
/// assert_eq!(error.line(), 2);
/// assert_eq!(error.kind(), &ErrorKind::MissingProject);
/// assert_eq!(error.to_string(), "line 2: the entry has no project after its time");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    line: usize,
    kind: ErrorKind,
}

impl ParseError {
    /// The mistake `kind`, on line `line` (counting from 1).
    pub fn new(line: usize, kind: ErrorKind) -> ParseError {
        ParseError { line, kind }
    }

    /// The line the mistake is on, counting from 1.
    pub fn line(&self) -> usize {
        self.line
    }

    /// What the mistake is.
    pub fn kind(&self) -> &ErrorKind {
        &self.kind
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind)
    }
}

impl Error for ParseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.kind)
    }
}
