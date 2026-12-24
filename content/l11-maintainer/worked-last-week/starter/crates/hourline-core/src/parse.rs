//! Reading a timesheet, line by line.
//!
//! A timesheet has three kinds of line:
//!
//! - a date line, `2026-11-02` with an optional day name after it, which
//!   starts a day;
//! - an entry, `09:00-10:30 acme/website Header layout #design`, which
//!   belongs to the date line above it;
//! - blank lines and comments, which start with `#` and are skipped.

use crate::date::{Date, Weekday};
use crate::duration::Duration;
use crate::entry::{Entry, Logged, Tag};
use crate::error::{ErrorKind, ParseError};
use crate::time::TimeOfDay;

/// Reads every entry in `text`, in the order they are written.
pub(crate) fn parse_entries(text: &str) -> Result<Vec<Entry>, ParseError> {
    // Some editors on Windows start a file with a byte-order mark.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut date = None;
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let content = line.trim();
        if content.is_empty() || content.starts_with('#') {
            continue;
        }
        let at_line = |kind| ParseError::new(number, kind);
        if starts_with_date(content) {
            date = Some(date_line(content).map_err(at_line)?);
        } else {
            let Some(date) = date else {
                return Err(at_line(ErrorKind::EntryBeforeDate));
            };
            entries.push(entry_line(date, content, number).map_err(at_line)?);
        }
    }
    Ok(entries)
}

/// Whether a line opens with something shaped like a date (`2026-`), as
/// date lines do and entries never can.
fn starts_with_date(line: &str) -> bool {
    let bytes = line.as_bytes();
    bytes.len() >= 5 && bytes[..4].iter().all(u8::is_ascii_digit) && bytes[4] == b'-'
}

/// Reads a date line: the date, and the day name if it has one.
fn date_line(line: &str) -> Result<Date, ErrorKind> {
    let mut words = line.split_whitespace();
    let date: Date = words.next().unwrap_or_default().parse()?;
    if let Some(word) = words.next() {
        let written: Weekday = word.parse()?;
        if written != date.weekday() {
            return Err(ErrorKind::WrongWeekday { date, written });
        }
    }
    match words.next() {
        Some(word) => Err(ErrorKind::TrailingText(word.to_string())),
        None => Ok(date),
    }
}

/// Reads an entry: its time, its project, then a description with tags
/// anywhere in it.
fn entry_line(date: Date, line: &str, number: usize) -> Result<Entry, ErrorKind> {
    let mut words = line.split_whitespace();
    let logged = logged(words.next().unwrap_or_default())?;
    let project = words.next().ok_or(ErrorKind::MissingProject)?.parse()?;
    let mut description = Vec::new();
    let mut tags = Vec::new();
    for word in words {
        if word.starts_with('#') {
            tags.push(word.parse::<Tag>()?);
        } else {
            description.push(word);
        }
    }
    Ok(Entry {
        date,
        logged,
        project,
        description: description.join(" "),
        tags,
        line: number,
    })
}

/// Reads the time at the start of an entry: `09:00-10:30` or a duration.
fn logged(text: &str) -> Result<Logged, ErrorKind> {
    if let Some((start, end)) = text.split_once('-') {
        let start: TimeOfDay = start.parse()?;
        let end: TimeOfDay = end.parse()?;
        if start.until(end).is_none() {
            return Err(ErrorKind::EndNotAfterStart { start, end });
        }
        return Ok(Logged::Span { start, end });
    }
    let amount: Duration = text.parse()?;
    if amount.is_zero() {
        Err(ErrorKind::ZeroDuration)
    } else {
        Ok(Logged::Amount(amount))
    }
}

/// Reads a run of ASCII digits as a number, refusing the signs, spaces and
/// empty text that `str::parse` would let through or choke on.
pub(crate) fn read_digits(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// Whether `text` can be a client, project or tag name: lower-case ASCII
/// letters, digits, `-` and `_`, and at least one of them.
pub(crate) fn is_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"-_".contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn error(text: &str) -> ParseError {
        parse_entries(text).unwrap_err()
    }

    #[test]
    fn reads_entries_under_their_date() {
        let entries = parse_entries(
            "# November\n\n2026-11-02 Mon\n  09:00-10:30  acme/website  Header layout  #design\n\
             1h15m internal Planning\n2026-11-03\n45m acme/website #review Fixes\n",
        )
        .unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].date.to_string(), "2026-11-02");
        assert_eq!(entries[0].description, "Header layout");
        assert_eq!(entries[1].duration(), Duration::from_minutes(75));
        assert_eq!(entries[2].date.to_string(), "2026-11-03");
        assert_eq!(entries[2].description, "Fixes");
        assert!(entries[2].has_tag("review"));
        assert_eq!(entries[2].line, 7);
    }

    #[test]
    fn reads_a_day_named_in_full() {
        let entries = parse_entries("2026-11-04 Wednesday\n1h internal\n").unwrap();
        assert_eq!(entries[0].date.to_string(), "2026-11-04");
        assert_eq!(
            error("2026-11-04 Thursday\n").to_string(),
            "line 1: 2026-11-04 is a Wednesday, not a Thursday"
        );
    }

    #[test]
    fn reads_windows_line_endings() {
        let entries = parse_entries("2026-11-02\r\n1h acme/website Header\r\n").unwrap();
        assert_eq!(entries[0].description, "Header");
    }

    #[test]
    fn skips_comments_between_entries() {
        let entries =
            parse_entries("2026-11-02\n1h internal\n# lunch\n  # indented too\n2h acme/app\n")
                .unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].line, 5);
    }

    #[test]
    fn skips_a_byte_order_mark() {
        let entries = parse_entries("\u{feff}2026-11-02\n1h acme/website Header\n").unwrap();
        assert_eq!(entries[0].date.to_string(), "2026-11-02");
    }

    #[test]
    fn says_which_line_is_wrong() {
        assert_eq!(error("1h internal\n").line(), 1);
        assert_eq!(error("1h internal\n").kind(), &ErrorKind::EntryBeforeDate);
        assert_eq!(
            error("2026-11-02\n\n10:00-09:00 internal\n").to_string(),
            "line 3: the entry ends at 09:00, which is not after it starts at 10:00 \
             (work past midnight is written as two entries)"
        );
        assert_eq!(
            error("2026-11-02 Tue\n").to_string(),
            "line 1: 2026-11-02 is a Monday, not a Tuesday"
        );
        assert_eq!(
            error("2026-11-02\n0m internal\n").kind(),
            &ErrorKind::ZeroDuration
        );
        assert_eq!(
            error("2026-11-02 Mon extra\n").kind(),
            &ErrorKind::TrailingText("extra".to_string())
        );
        assert_eq!(
            error("2026-11-02 Mon Mon\n").kind(),
            &ErrorKind::TrailingText("Mon".to_string())
        );
    }

    #[test]
    fn reads_only_whole_digit_runs() {
        assert_eq!(read_digits("0042"), Some(42));
        assert_eq!(read_digits("+1"), None);
        assert_eq!(read_digits(""), None);
        assert_eq!(read_digits("99999999999"), None);
    }

    #[test]
    fn keeps_tags_in_the_order_they_are_written() {
        let entries = parse_entries("2026-11-02\n1h internal #b Planning #a\n").unwrap();
        let tags: Vec<&str> = entries[0].tags.iter().map(|tag| tag.name()).collect();
        assert_eq!(tags, ["b", "a"]);
        assert_eq!(entries[0].description, "Planning");
    }
}
