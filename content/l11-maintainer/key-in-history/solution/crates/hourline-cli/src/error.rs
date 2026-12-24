//! What can go wrong when the command runs.

use std::error::Error;
use std::fmt;
use std::io;

use hourline_core::ParseError;

/// Why the command failed. `main.rs` prints it after `hourline: ` and exits
/// with [`CliError::exit_code`].
#[derive(Debug)]
pub enum CliError {
    /// The command line was wrong.
    Usage(String),
    /// A timesheet couldn't be read.
    Read {
        /// The timesheet, as it was named on the command line.
        path: String,
        /// Why it couldn't be read.
        source: io::Error,
    },
    /// A timesheet has a mistake in it.
    Parse {
        /// The timesheet, as it was named on the command line, or
        /// "standard input".
        path: String,
        /// The mistake, and its line.
        source: ParseError,
    },
    /// The output couldn't be written.
    Write(io::Error),
    /// `invoice` needs a Tallowbook key, and `TALLOWBOOK_KEY` has none.
    MissingKey,
    /// `check` found entries that overlap.
    Overlaps {
        /// How many pairs of entries overlap.
        count: usize,
    },
}

impl CliError {
    /// The process's exit code for this error: 2 for a mistake on the
    /// command line, 1 for anything else.
    pub fn exit_code(&self) -> u8 {
        match self {
            CliError::Usage(_) | CliError::MissingKey => 2,
            _ => 1,
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Usage(message) => f.write_str(message),
            CliError::Read { path, source } => write!(f, "cannot read {path}: {source}"),
            CliError::Parse { path, source } => write!(f, "{path}: {source}"),
            CliError::Write(source) => write!(f, "cannot write the output: {source}"),
            CliError::MissingKey => f.write_str(
                "`invoice` needs your Tallowbook key in TALLOWBOOK_KEY: set it in the shell \
                 that runs hourline, as in `export TALLOWBOOK_KEY=<your key>`",
            ),
            CliError::Overlaps { count: 1 } => f.write_str("found 1 pair of overlapping entries"),
            CliError::Overlaps { count } => write!(f, "found {count} pairs of overlapping entries"),
        }
    }
}

impl Error for CliError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            CliError::Read { source, .. } | CliError::Write(source) => Some(source),
            CliError::Parse { source, .. } => Some(source),
            CliError::Usage(_) | CliError::MissingKey | CliError::Overlaps { .. } => None,
        }
    }
}

impl From<io::Error> for CliError {
    /// An I/O error that isn't reading a timesheet is writing the output.
    fn from(error: io::Error) -> CliError {
        CliError::Write(error)
    }
}
