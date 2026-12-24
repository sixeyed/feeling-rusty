//! A whole timesheet.

use std::collections::BTreeSet;
use std::str::FromStr;

use crate::date::Date;
use crate::duration::Duration;
use crate::entry::Entry;
use crate::error::ParseError;
use crate::filter::Filter;
use crate::parse::parse_entries;
use crate::project::Project;
use crate::range::DateRange;
use crate::time::TimeOfDay;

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

/// Time on a day between two entries written as clock times, with nothing
/// logged against it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gap<'a> {
    /// The day the gap is on.
    pub date: Date,
    /// When the gap starts: the end of the entry before it.
    pub start: TimeOfDay,
    /// When the gap ends: the start of the entry after it.
    pub end: TimeOfDay,
    /// The entry the gap comes after. Of the entries before the gap, this is
    /// the one that ends last.
    pub before: &'a Entry,
    /// The entry the gap comes before.
    pub after: &'a Entry,
}

impl Gap<'_> {
    /// How long the gap is.
    pub fn duration(&self) -> Duration {
        self.start.until(self.end).unwrap_or_default()
    }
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
    pub fn dates(&self) -> Option<DateRange> {
        let first = self.entries.iter().map(|entry| entry.date).min()?;
        let last = self.entries.iter().map(|entry| entry.date).max()?;
        DateRange::new(first, last)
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

    /// The gaps between entries written as clock times, in date and time
    /// order: on each day, the time from the end of one entry to the start
    /// of the next, when nothing is logged in between.
    ///
    /// - Entries that touch, such as 09:00-10:00 and 10:00-11:00, leave no
    ///   gap.
    /// - Gaps are found within a day. The time between one day's last entry
    ///   and the next day's first isn't a gap.
    /// - An entry inside a longer one, such as a call taken in the middle of
    ///   a workshop, doesn't end the longer one's time: 09:00-12:00 and
    ///   10:00-10:30 leave no gap before 12:00.
    /// - Entries written as amounts, such as `1h30m`, have no place in the
    ///   day and are left out.
    ///
    /// ```
    /// use hourline_core::{Duration, Timesheet};
    ///
    /// let sheet = Timesheet::parse("\
    /// 2026-11-02 Mon
    /// 09:00-10:30  acme/website  Header layout
    /// 11:00-12:15  acme/website  Header layout
    /// 1h           internal      Planning
    /// ")?;
    /// let gaps: Vec<_> = sheet.gaps().collect();
    /// assert_eq!(gaps.len(), 1);
    /// assert_eq!(gaps[0].start.to_string(), "10:30");
    /// assert_eq!(gaps[0].duration(), Duration::from_minutes(30));
    /// # Ok::<(), hourline_core::ParseError>(())
    /// ```
    pub fn gaps(&self) -> impl Iterator<Item = Gap<'_>> {
        let mut spans: Vec<&Entry> = self
            .entries
            .iter()
            .filter(|entry| entry.span().is_some())
            .collect();
        spans.sort_by_key(|entry| (entry.date, entry.span()));

        // The entry that ends last of those so far today.
        let mut latest: Option<&Entry> = None;
        spans.into_iter().filter_map(move |entry| {
            let (start, end) = entry.span()?;
            let Some(before) = latest.filter(|before| before.date == entry.date) else {
                latest = Some(entry);
                return None;
            };
            let (_, covered) = before.span()?;
            // Sorted by start isn't sorted by end: an entry inside a longer
            // one mustn't take over from it.
            if end > covered {
                latest = Some(entry);
            }
            (covered < start).then_some(Gap {
                date: entry.date,
                start: covered,
                end: start,
                before,
                after: entry,
            })
        })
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
        assert_eq!(sheet.dates().unwrap().to_string(), "2026-11-02..2026-11-03");
        let projects: Vec<String> = sheet.projects().iter().map(|p| p.to_string()).collect();
        assert_eq!(projects, ["a", "b"]);
        assert_eq!(Timesheet::default().dates(), None);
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

    fn gaps(text: &str) -> Vec<String> {
        let sheet = Timesheet::parse(text).unwrap();
        let mut found = Vec::new();
        for gap in sheet.gaps() {
            found.push(format!("{} {}-{}", gap.date, gap.start, gap.end));
        }
        found
    }

    #[test]
    fn finds_the_time_between_entries() {
        assert_eq!(
            gaps("2026-11-02\n09:00-10:30 a\n11:00-12:00 b\n12:00-13:00 c\n13:45-14:00 a\n"),
            ["2026-11-02 10:30-11:00", "2026-11-02 13:00-13:45"]
        );
    }

    #[test]
    fn an_entry_inside_a_longer_one_leaves_no_gap() {
        assert_eq!(
            gaps("2026-11-02\n09:00-12:00 a\n10:00-10:30 b\n12:00-13:00 c\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn joins_two_sheets() {
        let mut sheet = Timesheet::parse("2026-11-02\n1h a\n").unwrap();
        sheet.extend(Timesheet::parse("2026-11-03\n1h b\n").unwrap());
        assert_eq!(sheet.len(), 2);
        assert_eq!(sheet.days(), 2);
    }
}
