//! Turning a report into text.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use crate::report::Report;

#[cfg(feature = "csv")]
mod csv;
mod markdown;
mod text;

/// The forms a report can be written in.
///
/// ```
/// use hourline_report::Format;
///
/// assert_eq!("markdown".parse(), Ok(Format::Markdown));
/// assert_eq!("md".parse(), Ok(Format::Markdown));
/// assert!("pdf".parse::<Format>().is_err());
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Format {
    /// A plain-text table for the terminal. The default.
    #[default]
    Text,
    /// A Markdown table, for pasting into an issue, a wiki or an email.
    Markdown,
    /// Comma-separated values for a spreadsheet, with machine-readable keys
    /// and times in minutes and in decimal hours. Only with the `csv`
    /// feature, which is on by default.
    #[cfg(feature = "csv")]
    Csv,
}

impl Format {
    /// Writes `report` in this format.
    pub fn render(self, report: &Report) -> String {
        match self {
            Format::Text => text::render(report),
            Format::Markdown => markdown::render(report),
            #[cfg(feature = "csv")]
            Format::Csv => csv::render(report),
        }
    }

    /// The names of the formats this build has, as `--format` takes them.
    pub fn names() -> &'static [&'static str] {
        if cfg!(feature = "csv") {
            &["text", "markdown", "csv"]
        } else {
            &["text", "markdown"]
        }
    }
}

impl FromStr for Format {
    type Err = FormatError;

    /// Reads `text`, `markdown` (or `md`) or `csv`, in any case.
    fn from_str(name: &str) -> Result<Format, FormatError> {
        match name.to_ascii_lowercase().as_str() {
            "text" => Ok(Format::Text),
            "markdown" | "md" => Ok(Format::Markdown),
            #[cfg(feature = "csv")]
            "csv" => Ok(Format::Csv),
            #[cfg(not(feature = "csv"))]
            "csv" => Err(FormatError::NotBuilt("csv")),
            _ => Err(FormatError::Unknown(name.to_string())),
        }
    }
}

/// A format name that can't be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    /// A name that isn't a format at all.
    Unknown(String),
    /// A format that this build was made without.
    NotBuilt(&'static str),
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatError::Unknown(name) => write!(
                f,
                "`{name}` is not an output format: use one of {}",
                Format::names().join(", ")
            ),
            FormatError::NotBuilt(name) => write!(
                f,
                "this build of hourline has no {name} output: build it with the `{name}` feature"
            ),
        }
    }
}

impl Error for FormatError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_which_formats_there_are() {
        let error = "pdf".parse::<Format>().unwrap_err();
        assert!(error
            .to_string()
            .starts_with("`pdf` is not an output format: use one of text, markdown"));
    }

    #[cfg(feature = "csv")]
    #[test]
    fn reads_csv_with_the_feature() {
        assert_eq!("CSV".parse(), Ok(Format::Csv));
    }

    #[cfg(not(feature = "csv"))]
    #[test]
    fn refuses_csv_without_the_feature() {
        assert_eq!("csv".parse::<Format>(), Err(FormatError::NotBuilt("csv")));
    }
}
