//! A whole timesheet.

use std::collections::BTreeSet;
use std::str::FromStr;

use crate::date::Date;
use crate::duration::Duration;
use crate::entry::Entry;
use crate::error::ParseError;
use crate::filter::{Filter, Select};
use crate::parse::parse_entries;
use crate::project::Project;
use crate::range::DateRange;

/// A timesheet: every entry in it, in the order they were written.
///
/// ```
/// use hourline_core::{Duration, Timesheet};
///
/// let sheet: Timesheet = "\
/// 2026-11-02 Mon
/// 09:00-10:30  acme/website  Header layout
/// 1h15m        internal      Planning
/// 2026-11-03 Tue
/// 2h           acme/website  Checkout
/// ".parse()?;
/// assert_eq!(sheet.len(), 3);
/// assert_eq!(sheet.days(), 2);
/// assert_eq!(sheet.total(), Duration::from_minutes(285));
/// # Ok::<(), hourline_core::ParseError>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Timesheet {
    entries: Vec<Entry>,
}

/// Two entries on the same day whose clock times overlap, which usually
/// means one of them was written down wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Overlap<'a> {
    /// The entry that starts first (or comes first in the file, when both
    /// start together).
    pub first: &'a Entry,
    /// The entry that starts before `first` has finished.
    pub second: &'a Entry,
}

impl Timesheet {
    /// Reads a timesheet. The first mistake in it is an error, with the line
    /// it is on.
    pub fn parse(text: &str) -> Result<Timesheet, ParseError> {
        parse_entries(text).map(Timesheet::from_entries)
    }

    /// A timesheet holding `entries`.
    pub fn from_entries(entries: Vec<Entry>) -> Timesheet {
        Timesheet { entries }
    }

    /// Every entry, in the order they were written.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// How many entries there are.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there are no entries at all.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// All the time in the timesheet.
    pub fn total(&self) -> Duration {
        self.entries.iter().map(Entry::duration).sum()
    }

    /// How many different days have at least one entry.
    pub fn days(&self) -> usize {
        self.entries
            .iter()
            .map(|entry| entry.date)
            .collect::<BTreeSet<Date>>()
            .len()
    }

    /// From the earliest entry's date to the latest's, or `None` when there
    /// are no entries.
    pub fn date_range(&self) -> Option<DateRange> {
        let first = self.entries.iter().map(|entry| entry.date).min()?;
        let last = self.entries.iter().map(|entry| entry.date).max()?;
        DateRange::new(first, last)
    }

    /// The old name of [`date_range`](Timesheet::date_range), which reads as
    /// if it gave the dates themselves, as [`DateRange::dates`] does.
    #[deprecated(
        since = "0.4.1",
        note = "renamed to `date_range`, since it gives a range, not the dates in it"
    )]
    pub fn dates(&self) -> Option<DateRange> {
        self.date_range()
    }

    /// Every project with time against it, in order, each once.
    pub fn projects(&self) -> Vec<&Project> {
        let projects: BTreeSet<&Project> =
            self.entries.iter().map(|entry| &entry.project).collect();
        projects.into_iter().collect()
    }

    /// A timesheet of the entries `filter` keeps.
    pub fn filter(&self, filter: &Filter) -> Timesheet {
        let entries = self
            .entries
            .iter()
            .filter(|entry| filter.matches(entry))
            .cloned()
            .collect();
        Timesheet::from_entries(entries)
    }

    /// A timesheet of the entries that aren't tagged `name`, which may be
    /// written with or without its `#`. Goes after a filter, as in
    /// `sheet.filter(&filter).without_tag("unbilled")`.
    pub fn without_tag(&self, name: &str) -> Timesheet {
        let name = name.trim_start_matches('#');
        let entries = self
            .entries
            .iter()
            .filter(|entry| !entry.has_tag(name))
            .cloned()
            .collect();
        Timesheet::from_entries(entries)
    }

    /// A timesheet of the entries `rule` selects, for a rule a [`Filter`]
    /// can't express.
    pub fn select(&self, rule: &dyn Select) -> Timesheet {
        let entries = self
            .entries
            .iter()
            .filter(|entry| rule.selects(entry))
            .cloned()
            .collect();
        Timesheet::from_entries(entries)
    }

    /// Adds the entries of `other` after this one's, as if the two files
    /// had been one.
    pub fn extend(&mut self, other: Timesheet) {
        self.entries.extend(other.entries);
    }

    /// Every pair of entries written as clock times that overlap on the same
    /// day, in date and time order. Entries written as amounts can't overlap
    /// anything.
    pub fn overlaps(&self) -> Vec<Overlap<'_>> {
        let mut spans: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|entry| entry.span().is_some())
            .collect();
        spans.sort_by_key(|entry| (entry.date, entry.span()));

        let mut overlaps = Vec::new();
        for (index, first) in spans.iter().enumerate() {
            let Some((_, end)) = first.span() else {
                continue;
            };
            for second in &spans[index + 1..] {
                match second.span() {
                    Some((start, _)) if second.date == first.date && start < end => {
                        overlaps.push(Overlap { first, second });
                    }
                    _ => break,
                }
            }
        }
        overlaps
    }
}

impl FromStr for Timesheet {
    type Err = ParseError;

    fn from_str(text: &str) -> Result<Timesheet, ParseError> {
        Timesheet::parse(text)
    }
}

impl<'a> IntoIterator for &'a Timesheet {
    type Item = &'a Entry;
    type IntoIter = std::slice::Iter<'a, Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_and_counts() {
        let sheet = Timesheet::parse("2026-11-03\n1h a\n2026-11-02\n30m b\n15m a\n").unwrap();
        assert_eq!(sheet.total(), Duration::from_minutes(105));
        assert_eq!(sheet.days(), 2);
        assert_eq!(
            sheet.date_range().unwrap().to_string(),
            "2026-11-02..2026-11-03"
        );
        let projects: Vec<String> = sheet.projects().iter().map(|p| p.to_string()).collect();
        assert_eq!(projects, ["a", "b"]);
        assert_eq!(Timesheet::default().date_range(), None);
    }

    #[test]
    fn finds_entries_that_overlap() {
        let sheet = Timesheet::parse(
            "2026-11-02\n09:00-10:30 a\n10:00-11:00 b\n10:45-12:00 c\n2h d\n\
             2026-11-03\n09:00-10:00 a\n10:00-11:00 b\n",
        )
        .unwrap();
        let pairs: Vec<(usize, usize)> = sheet
            .overlaps()
            .iter()
            .map(|overlap| (overlap.first.line, overlap.second.line))
            .collect();
        assert_eq!(pairs, [(2, 3), (3, 4)]);
    }

    #[test]
    fn joins_two_sheets() {
        let mut sheet = Timesheet::parse("2026-11-02\n1h a\n").unwrap();
        sheet.extend(Timesheet::parse("2026-11-03\n1h b\n").unwrap());
        assert_eq!(sheet.len(), 2);
        assert_eq!(sheet.days(), 2);
    }
}
