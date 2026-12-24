//! Plain-text timesheets: the file format, and the types it is made of.
//!
//! A timesheet is a text file with a date on a line of its own, followed by
//! that day's entries:
//!
//! ```text
//! 2026-11-02 Mon
//! 09:00-10:30  acme/website  Header layout  #design
//! 1h15m        internal      Planning
//! ```
//!
//! [`Timesheet::parse`] reads one, and every entry comes back as an
//! [`Entry`] with its [`Date`], its [`Duration`], its [`Project`] and its
//! [`Tag`]s. The format is described in full in the project's README.
//!
//! ```
//! use hourline_core::{Duration, Timesheet};
//!
//! let sheet = Timesheet::parse("2026-11-02\n09:00-10:30 acme/website Header layout\n")?;
//! assert_eq!(sheet.total(), Duration::from_minutes(90));
//! # Ok::<(), hourline_core::ParseError>(())
//! ```
//!
//! Nothing here knows about reports or the command line: grouping and
//! rendering are in `hourline-report`, and the `hourline` command is in
//! `hourline-cli`.

mod date;
mod duration;
mod entry;
mod error;
mod filter;
mod parse;
mod project;
mod range;
mod sheet;
mod time;

pub use date::{Date, LongDate, Weekday};
pub use duration::{DecimalHours, Duration};
pub use entry::{Entry, Logged, Tag};
pub use error::{ErrorKind, ParseError};
pub use filter::{Filter, Select, Selection};
pub use project::Project;
pub use range::DateRange;
pub use sheet::{Overlap, Timesheet};
pub use time::TimeOfDay;
