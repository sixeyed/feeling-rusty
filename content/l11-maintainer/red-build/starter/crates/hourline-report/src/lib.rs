//! Reports on hourline timesheets: the time in a timesheet grouped by day,
//! week, month, client, project or tag, and rendered as text, Markdown or
//! CSV.
//!
//! ```
//! use hourline_core::Timesheet;
//! use hourline_report::{Format, Grouping, Report, ReportOptions};
//!
//! let sheet = Timesheet::parse(
//!     "2026-11-02\n09:00-10:30 acme/website Header\n1h internal Planning\n",
//! )?;
//! let options = ReportOptions {
//!     grouping: Grouping::Project,
//!     ..ReportOptions::default()
//! };
//! let report = Report::build(&sheet, &options);
//! assert_eq!(report.total.to_string(), "2h 30m");
//! assert_eq!(report.groups.len(), 2);
//! print!("{}", Format::Text.render(&report));
//! # Ok::<(), hourline_core::ParseError>(())
//! ```
//!
//! Reading timesheets is `hourline-core`'s job; this crate only adds things
//! up and lays them out.

mod grouping;
mod render;
mod report;
mod rounding;
mod tags;

pub use grouping::{GroupKey, Grouping, GroupingError};
pub use render::{Format, FormatError};
pub use report::{Group, Report, ReportOptions};
pub use rounding::Rounding;
pub use tags::{tag_totals, TagTotal};
