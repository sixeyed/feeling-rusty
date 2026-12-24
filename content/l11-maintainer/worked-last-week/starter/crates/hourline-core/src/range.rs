//! Runs of consecutive dates.

use std::fmt;
use std::str::FromStr;

use crate::date::Date;
use crate::error::ErrorKind;

/// The dates from `start` to `end`, both included.
///
/// Written `2026-11-02..2026-11-08`.
///
/// ```
/// use hourline_core::{Date, DateRange};
///
/// let range: DateRange = "2026-11-02..2026-11-08".parse()?;
/// assert_eq!(range.days(), 7);
/// assert!(range.contains("2026-11-08".parse()?));
/// assert!(!range.contains("2026-11-09".parse()?));
/// # Ok::<(), hourline_core::ErrorKind>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DateRange {
    start: Date,
    end: Date,
}

impl DateRange {
    /// The dates from `start` to `end`, or `None` if `end` is before
    /// `start`.
    pub fn new(start: Date, end: Date) -> Option<DateRange> {
        (start <= end).then_some(DateRange { start, end })
    }

    /// A range of one day.
    pub fn day(date: Date) -> DateRange {
        DateRange {
            start: date,
            end: date,
        }
    }

    /// Every day in the month `date` is in.
    pub fn month_of(date: Date) -> DateRange {
        DateRange {
            start: date.month_start(),
            end: date.month_end(),
        }
    }

    /// The first day in the range.
    pub fn start(self) -> Date {
        self.start
    }

    /// The last day in the range.
    pub fn end(self) -> Date {
        self.end
    }

    /// Whether `date` is in the range.
    pub fn contains(self, date: Date) -> bool {
        self.start <= date && date <= self.end
    }

    /// How many days the range has. Never less than one.
    pub fn days(self) -> i64 {
        self.start.days_until(self.end) + 1
    }

    /// Every date in the range, in order.
    pub fn dates(self) -> impl Iterator<Item = Date> {
        (0..self.days()).map(move |offset| self.start.add_days(offset))
    }

    /// The dates in both this range and `other`, if there are any.
    pub fn intersect(self, other: DateRange) -> Option<DateRange> {
        DateRange::new(self.start.max(other.start), self.end.min(other.end))
    }
}

impl fmt::Display for DateRange {
    /// Writes the range as `2026-11-02..2026-11-08`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}

impl FromStr for DateRange {
    type Err = ErrorKind;

    /// Reads `FROM..TO`, such as `2026-11-02..2026-11-08`.
    fn from_str(text: &str) -> Result<DateRange, ErrorKind> {
        let invalid = || ErrorKind::InvalidRange(text.to_string());
        let (start, end) = text.split_once("..").ok_or_else(invalid)?;
        DateRange::new(start.parse()?, end.parse()?).ok_or_else(invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Date {
        text.parse().unwrap()
    }

    #[test]
    fn reads_and_writes_from_to() {
        let range: DateRange = "2026-10-26..2026-11-01".parse().unwrap();
        assert_eq!(range.to_string(), "2026-10-26..2026-11-01");
        assert_eq!(
            "2026-11-08..2026-11-02".parse::<DateRange>(),
            Err(ErrorKind::InvalidRange(
                "2026-11-08..2026-11-02".to_string()
            ))
        );
        assert_eq!(
            "2026-11-02".parse::<DateRange>(),
            Err(ErrorKind::InvalidRange("2026-11-02".to_string()))
        );
    }

    #[test]
    fn lists_its_dates_in_order() {
        let dates: Vec<String> = DateRange::new(date("2026-12-30"), date("2027-01-02"))
            .unwrap()
            .dates()
            .map(|date| date.to_string())
            .collect();
        assert_eq!(
            dates,
            ["2026-12-30", "2026-12-31", "2027-01-01", "2027-01-02"]
        );
    }

    #[test]
    fn covers_a_whole_month() {
        let february = DateRange::month_of(date("2028-02-14"));
        assert_eq!(february.days(), 29);
        assert_eq!(february.start(), date("2028-02-01"));
    }

    #[test]
    fn intersects_with_another_range() {
        let first: DateRange = "2026-11-01..2026-11-10".parse().unwrap();
        let second: DateRange = "2026-11-08..2026-11-20".parse().unwrap();
        assert_eq!(
            first.intersect(second),
            Some("2026-11-08..2026-11-10".parse().unwrap())
        );
        assert_eq!(first.intersect(DateRange::day(date("2026-12-01"))), None);
    }

    #[test]
    fn intersects_with_a_range_inside_it() {
        let month: DateRange = "2026-11-01..2026-11-30".parse().unwrap();
        let week: DateRange = "2026-11-09..2026-11-15".parse().unwrap();
        assert_eq!(month.intersect(week), Some(week));
        assert_eq!(week.intersect(month), Some(week));
    }
}
