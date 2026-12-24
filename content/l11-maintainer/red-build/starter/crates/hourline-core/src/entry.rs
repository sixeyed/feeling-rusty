//! One line of work in a timesheet.

use std::fmt;
use std::str::FromStr;

use crate::date::Date;
use crate::duration::Duration;
use crate::error::ErrorKind;
use crate::parse::is_name;
use crate::project::Project;
use crate::time::TimeOfDay;

/// How an entry's time was written down: as a span of the clock, or as an
/// amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Logged {
    /// From one time of day to a later one, such as `09:00-10:30`.
    Span {
        /// When the work started.
        start: TimeOfDay,
        /// When it stopped. Always later than `start`.
        end: TimeOfDay,
    },
    /// An amount of time with no clock times, such as `1h30m`. Never zero.
    Amount(Duration),
}

impl Logged {
    /// How much time this is.
    pub fn duration(self) -> Duration {
        match self {
            Logged::Span { start, end } => start.until(end).unwrap_or_default(),
            Logged::Amount(duration) => duration,
        }
    }
}

/// A word that labels an entry, written `#review` in a timesheet.
///
/// The `#` isn't part of the name. Names use lower-case letters, digits,
/// `-` and `_`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tag(String);

impl Tag {
    /// The tag called `name`, which is written without its `#`.
    pub fn new(name: &str) -> Result<Tag, ErrorKind> {
        if is_name(name) {
            Ok(Tag(name.to_string()))
        } else {
            Err(ErrorKind::InvalidTag(format!("#{name}")))
        }
    }

    /// The tag's name, without its `#`.
    pub fn name(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Tag {
    /// Writes the tag as a timesheet does, with its `#`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&format!("#{}", self.0))
    }
}

impl FromStr for Tag {
    type Err = ErrorKind;

    /// Reads a tag written with its `#`, such as `#review`.
    fn from_str(text: &str) -> Result<Tag, ErrorKind> {
        match text.strip_prefix('#') {
            Some(name) => Tag::new(name),
            None => Err(ErrorKind::InvalidTag(text.to_string())),
        }
    }
}

/// One entry in a timesheet: some time spent on a project on a date.
///
/// ```
/// use hourline_core::{Duration, Timesheet};
///
/// let sheet = Timesheet::parse("2026-11-02\n09:00-10:30 acme/website Header layout #design\n")?;
/// let entry = &sheet.entries()[0];
/// assert_eq!(entry.duration(), Duration::from_minutes(90));
/// assert_eq!(entry.description, "Header layout");
/// assert!(entry.has_tag("design"));
/// assert_eq!(entry.line, 2);
/// # Ok::<(), hourline_core::ParseError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The day the work was done: the date line above the entry.
    pub date: Date,
    /// The time spent, as it was written.
    pub logged: Logged,
    /// What it was spent on.
    pub project: Project,
    /// What was done, with the tags taken out. May be empty.
    pub description: String,
    /// The entry's tags, in the order they were written.
    pub tags: Vec<Tag>,
    /// The line of the timesheet the entry is on, counting from 1.
    pub line: usize,
}

impl Entry {
    /// How much time the entry records.
    pub fn duration(&self) -> Duration {
        self.logged.duration()
    }

    /// The clock times the entry ran between, if it was written that way.
    pub fn span(&self) -> Option<(TimeOfDay, TimeOfDay)> {
        match self.logged {
            Logged::Span { start, end } => Some((start, end)),
            Logged::Amount(_) => None,
        }
    }

    /// Whether the entry has the tag called `name` (written without its `#`).
    pub fn has_tag(&self, name: &str) -> bool {
        self.tags.iter().any(|tag| tag.name() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tags_with_their_hash() {
        assert_eq!("#review".parse::<Tag>().unwrap().name(), "review");
        assert_eq!("#review".parse::<Tag>().unwrap().to_string(), "#review");
        assert_eq!(
            "review".parse::<Tag>(),
            Err(ErrorKind::InvalidTag("review".to_string()))
        );
        assert_eq!(
            "#Review".parse::<Tag>(),
            Err(ErrorKind::InvalidTag("#Review".to_string()))
        );
        assert!("#".parse::<Tag>().is_err());
    }

    #[test]
    fn a_span_lasts_from_start_to_end() {
        let logged = Logged::Span {
            start: TimeOfDay::new(9, 0).unwrap(),
            end: TimeOfDay::new(10, 15).unwrap(),
        };
        assert_eq!(logged.duration(), Duration::from_minutes(75));
        assert_eq!(
            Logged::Amount(Duration::from_hours(2)).duration(),
            Duration::from_hours(2)
        );
    }
}
