//! Choosing which entries to look at.

use crate::date::Date;
use crate::entry::Entry;
use crate::range::DateRange;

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

    /// Whether the filter keeps `entry`.
    pub fn matches(&self, entry: &Entry) -> bool {
        self.from.map_or(true, |from| entry.date >= from)
            && self.to.map_or(true, |to| entry.date <= to)
            && self
                .project
                .as_deref()
                .map_or(true, |pattern| entry.project.matches(pattern))
            && self.tag.as_deref().map_or(true, |tag| entry.has_tag(tag))
    }

    /// Whether the filter keeps everything.
    pub fn is_empty(&self) -> bool {
        *self == Filter::default()
    }
}

/// Which entries to keep, like a [`Filter`], with room to grow.
///
/// Its fields are private, so code outside hourline-core can't build one
/// with a struct literal or take one apart with a pattern, and a new
/// condition can be added to it in a minor release without breaking
/// anyone. Start from [`Selection::new`] (or `Default`) and add conditions
/// with its methods, or turn an existing `Filter` into one. Every
/// condition must hold, and a new selection keeps everything.
///
/// ```
/// use hourline_core::{Selection, Timesheet};
///
/// let sheet = Timesheet::parse(
///     "2026-11-02\n1h acme/website #review\n30m acme/website #unbilled\n2h internal\n",
/// )?;
/// let billable = Selection::new().project("acme").without_tag("unbilled");
/// assert_eq!(sheet.select(&billable).len(), 1);
/// # Ok::<(), hourline_core::ParseError>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    /// The conditions a `Filter` can hold.
    filter: Filter,
    /// Tags to leave out, each written without its `#`.
    without_tags: Vec<String>,
}

impl Selection {
    /// A selection that keeps everything.
    pub fn new() -> Selection {
        Selection::default()
    }

    /// Keeps only the entries in `range`.
    pub fn within(mut self, range: DateRange) -> Selection {
        self.filter = self.filter.within(range);
        self
    }

    /// Keeps only the entries for `pattern`: a project, or every project of
    /// a client.
    pub fn project(mut self, pattern: &str) -> Selection {
        self.filter = self.filter.project(pattern);
        self
    }

    /// Keeps only the entries tagged `name` (written with or without its
    /// `#`).
    pub fn tag(mut self, name: &str) -> Selection {
        self.filter = self.filter.tag(name);
        self
    }

    /// Leaves out the entries tagged `name` (written with or without its
    /// `#`). Called again, it leaves out that tag as well.
    pub fn without_tag(mut self, name: &str) -> Selection {
        self.without_tags
            .push(name.trim_start_matches('#').to_string());
        self
    }

    /// Whether the selection keeps `entry`.
    pub fn matches(&self, entry: &Entry) -> bool {
        self.filter.matches(entry) && !self.without_tags.iter().any(|tag| entry.has_tag(tag))
    }
}

impl From<Filter> for Selection {
    /// A selection that keeps what `filter` keeps.
    fn from(filter: Filter) -> Selection {
        Selection {
            filter,
            without_tags: Vec::new(),
        }
    }
}

/// A rule for which entries to keep. [`Filter`] is one; implement it for a
/// rule of your own, and [`Timesheet::select`](crate::Timesheet::select)
/// keeps the entries it selects.
///
/// ```
/// use hourline_core::{Entry, Select, Timesheet};
///
/// /// Only the entries written as clock times.
/// struct OnTheClock;
///
/// impl Select for OnTheClock {
///     fn selects(&self, entry: &Entry) -> bool {
///         entry.span().is_some()
///     }
/// }
///
/// let sheet = Timesheet::parse("2026-11-02\n09:00-10:30 acme/website\n1h internal\n")?;
/// assert_eq!(sheet.select(&OnTheClock).len(), 1);
/// # Ok::<(), hourline_core::ParseError>(())
/// ```
pub trait Select {
    /// Whether `entry` is one to keep.
    fn selects(&self, entry: &Entry) -> bool;
}

impl Select for Filter {
    fn selects(&self, entry: &Entry) -> bool {
        self.matches(entry)
    }
}

impl Select for Selection {
    fn selects(&self, entry: &Entry) -> bool {
        self.matches(entry)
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
}
