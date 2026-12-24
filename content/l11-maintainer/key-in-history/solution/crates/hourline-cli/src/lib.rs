//! The `hourline` command, as a library.
//!
//! Everything the command does is in [`run`], which takes its arguments, its
//! input and output, today's date and the environment from the caller. `main.rs` passes the
//! real ones; tests pass their own, so that nothing depends on the clock or
//! the terminal.
//!
//! ```
//! use hourline_cli::{run, Io};
//!
//! let mut stdin = "2026-11-02\n09:00-10:30 acme/website Header\n".as_bytes();
//! let mut stdout = Vec::new();
//! let mut io = Io {
//!     stdin: &mut stdin,
//!     stdout: &mut stdout,
//!     today: "2026-11-04".parse()?,
//!     env: &|_| None,
//! };
//! run(&["total", "-"], &mut io)?;
//! assert_eq!(String::from_utf8(stdout)?, "1h 30m\n");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::io::{Read, Write};

use hourline_core::Date;

mod args;
mod commands;
mod error;
pub mod invoice;
mod period;

pub use args::{Command, ReportArgs, USAGE};
pub use error::CliError;
pub use period::Period;

/// Where a run of the command reads from and writes to, and what day it
/// thinks it is.
pub struct Io<'a> {
    /// Read when a timesheet is named `-`.
    pub stdin: &'a mut dyn Read,
    /// Where reports and messages go. Errors are returned, not written.
    pub stdout: &'a mut dyn Write,
    /// The date `--this-week` and friends count from.
    pub today: Date,
    /// Looks up an environment variable, as `std::env::var` would, giving
    /// `None` for one that isn't set. `main.rs` passes the real environment.
    pub env: &'a dyn Fn(&str) -> Option<String>,
}

/// Runs the command with `args`, not including the program's own name, as
/// in `["report", "--by", "week", "november.hours"]`.
pub fn run<S: AsRef<str>>(args: &[S], io: &mut Io<'_>) -> Result<(), CliError> {
    let command = Command::parse(args)?;
    commands::execute(&command, io)
}
