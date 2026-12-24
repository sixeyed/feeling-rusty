//! Choosing which entries to look at.

use crate::date::Date;
use crate::entry::Entry;
use crate::range::DateRange;

/// Which of a [`Filter`]'s conditions left an entry out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftOut {
    /// The entry is before the filter's `from` date.
    BeforeFrom,
    /// The entry is after the filter's `to` date.
    AfterTo,
    /// The entry's project isn't the filter's project, or one of its
    /// client's.
    Project,
    /// The entry doesn't have the filter's tag.
    Tag,
}

/// Which entries to keep. Every condition that is set must hold, and an
/// empty filter keeps everything.
///
/// ```
/// use hourline_core::{Filter, Timesheet};
///
/// let sheet = Timesheet::parse(
///     "2026-11-02\n1h acme/website #review\n2026-11-03\n2h acme/app\n30m internal #review\n",
/// )?;
/// let filter = Filter::new().project("acme").tag("review");
/// assert_eq!(sheet.filter(&filter).len(), 1);
/// # Ok::<(), hourline_core::ParseError>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filter {
    /// Leave out entries before this date.
    pub from: Option<Date>,
    /// Leave out entries after this date.
    pub to: Option<Date>,
    /// Keep only this project, or every project of this client, as
    /// [`Project::matches`](crate::Project::matches) reads it.
    pub project: Option<String>,
    /// Keep only entries with this tag, written without its `#`.
    pub tag: Option<String>,
}

impl Filter {
    /// A filter that keeps everything.
    pub fn new() -> Filter {
        Filter::default()
    }

    /// Keeps only the entries in `range`.
    pub fn within(mut self, range: DateRange) -> Filter {
        self.from = Some(range.start());
        self.to = Some(range.end());
        self
    }

    /// Keeps only the entries for `pattern`: a project, or every project of
    /// a client.
    pub fn project(mut self, pattern: &str) -> Filter {
        self.project = Some(pattern.to_string());
        self
    }

    /// Keeps only the entries tagged `name` (written without its `#`).
    pub fn tag(mut self, name: &str) -> Filter {
        self.tag = Some(name.trim_start_matches('#').to_string());
        self
    }

    /// The dates the filter allows, if it limits both ends.
    pub fn range(&self) -> Option<DateRange> {
        DateRange::new(self.from?, self.to?)
    }

    /// The first of the filter's conditions that leaves `entry` out, in the
    /// order dates, project, tag; or `None` when the filter keeps it. A
    /// report can use it to say why an entry it was expected to count isn't
    /// there.
    pub fn left_out_by(&self, entry: &Entry) -> Option<LeftOut> {
        if self.from.is_some_and(|from| entry.date < from) {
            return Some(LeftOut::BeforeFrom);
        }
        if self.to.is_some_and(|to| entry.date > to) {
            return Some(LeftOut::AfterTo);
        }
        if let Some(pattern) = self.project.as_deref() {
            if !entry.project.matches(pattern) {
                return Some(LeftOut::Project);
            }
        }
        if let Some(tag) = self.tag.as_deref() {
            if !entry.has_tag(tag) {
                return Some(LeftOut::Tag);
            }
        }
        None
    }

    /// Whether the filter keeps `entry`: whether no condition leaves it out.
    pub fn matches(&self, entry: &Entry) -> bool {
        self.left_out_by(entry).is_none()
    }

    /// Whether the filter keeps everything.
    pub fn is_empty(&self) -> bool {
        *self == Filter::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Timesheet;

    const SHEET: &str = "2026-11-01\n1h acme/website\n2026-11-02\n2h acme/app #review\n\
                         2026-11-03\n30m internal #review\n";

    fn kept(filter: &Filter) -> Vec<usize> {
        let sheet = Timesheet::parse(SHEET).unwrap();
        sheet
            .entries()
            .iter()
            .filter(|entry| filter.matches(entry))
            .map(|entry| entry.line)
            .collect()
    }

    #[test]
    fn an_empty_filter_keeps_everything() {
        assert!(Filter::new().is_empty());
        assert_eq!(kept(&Filter::new()), [2, 4, 6]);
    }

    #[test]
    fn keeps_dates_inside_both_ends() {
        let range = "2026-11-02..2026-11-03".parse().unwrap();
        assert_eq!(kept(&Filter::new().within(range)), [4, 6]);
        let from_only = Filter {
            from: Some("2026-11-03".parse().unwrap()),
            ..Filter::default()
        };
        assert_eq!(kept(&from_only), [6]);
        assert_eq!(from_only.range(), None);
    }

    #[test]
    fn keeps_a_client_or_a_tag() {
        assert_eq!(kept(&Filter::new().project("acme")), [2, 4]);
        assert_eq!(kept(&Filter::new().tag("#review")), [4, 6]);
        assert_eq!(kept(&Filter::new().project("acme").tag("review")), [4]);
    }

    fn left_out(filter: &Filter) -> Vec<Option<LeftOut>> {
        let sheet = Timesheet::parse(SHEET).unwrap();
        sheet
            .entries()
            .iter()
            .map(|entry| filter.left_out_by(entry))
            .collect()
    }

    #[test]
    fn says_which_condition_left_an_entry_out() {
        assert_eq!(left_out(&Filter::new()), [None, None, None]);
        let range = "2026-11-02..2026-11-02".parse().unwrap();
        assert_eq!(
            left_out(&Filter::new().within(range)),
            [Some(LeftOut::BeforeFrom), None, Some(LeftOut::AfterTo)]
        );
        assert_eq!(
            left_out(&Filter::new().project("acme").tag("review")),
            [Some(LeftOut::Tag), None, Some(LeftOut::Project)]
        );
    }

    #[test]
    fn checks_the_dates_before_the_project() {
        let filter = Filter {
            to: Some("2026-11-01".parse().unwrap()),
            ..Filter::new().project("bramble")
        };
        assert_eq!(
            left_out(&filter),
            [
                Some(LeftOut::Project),
                Some(LeftOut::AfterTo),
                Some(LeftOut::AfterTo)
            ]
        );
    }
}
