//! Building a report from a timesheet.

use std::collections::BTreeMap;

use hourline_core::{DateRange, Duration, Entry, Filter, Timesheet};

use crate::grouping::{GroupKey, Grouping};
use crate::rounding::Rounding;

/// What a report should show.
///
/// Every field is public, and `Default` gives a report by project of every
/// entry, unrounded:
///
/// ```
/// use hourline_report::{Grouping, ReportOptions, Rounding};
///
/// let options = ReportOptions {
///     grouping: Grouping::Week,
///     then_by: Some(Grouping::Project),
///     ..ReportOptions::default()
/// };
/// assert_eq!(options.rounding, Rounding::Exact);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportOptions {
    /// How to group the entries.
    pub grouping: Grouping,
    /// How to group the entries inside each group again, if at all.
    pub then_by: Option<Grouping>,
    /// How each entry's time is rounded before it is added up.
    pub rounding: Rounding,
    /// Which entries to include.
    pub filter: Filter,
}

/// One group in a report, and the time in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// What the entries in the group have in common.
    pub key: GroupKey,
    /// The time in the group, after rounding.
    pub total: Duration,
    /// How many entries are in the group.
    pub entries: usize,
    /// The group's entries grouped again by
    /// [`ReportOptions::then_by`], or empty when that is `None`.
    pub subgroups: Vec<Group>,
}

/// The time in a timesheet, grouped. [`Format`](crate::Format) turns it into
/// text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// How the entries were grouped.
    pub grouping: Grouping,
    /// How each group was grouped again, if at all.
    pub then_by: Option<Grouping>,
    /// The groups, in [`GroupKey`] order.
    pub groups: Vec<Group>,
    /// The time in every included entry, after rounding. By tag, an entry
    /// in two groups still counts once here.
    pub total: Duration,
    /// How many entries were included.
    pub entries: usize,
    /// The dates the report covers: the filter's, when it limits both ends,
    /// or else from the first included entry to the last.
    pub range: Option<DateRange>,
    /// How entries were rounded.
    pub rounding: Rounding,
}

impl Report {
    /// Groups and totals the entries in `sheet` that `options` asks for.
    pub fn build(sheet: &Timesheet, options: &ReportOptions) -> Report {
        let included: Vec<(&Entry, Duration)> = sheet
            .entries()
            .iter()
            .filter(|entry| options.filter.matches(entry))
            .map(|entry| (entry, options.rounding.apply(entry.duration())))
            .collect();
        let range = options.filter.range().or_else(|| {
            let first = included.iter().map(|(entry, _)| entry.date).min()?;
            let last = included.iter().map(|(entry, _)| entry.date).max()?;
            DateRange::new(first, last)
        });
        Report {
            grouping: options.grouping,
            then_by: options.then_by,
            groups: group(&included, options.grouping, options.then_by),
            total: included.iter().map(|(_, time)| *time).sum(),
            entries: included.len(),
            range,
            rounding: options.rounding,
        }
    }

    /// The group with `key`, if there is one.
    pub fn group(&self, key: &GroupKey) -> Option<&Group> {
        self.groups.iter().find(|group| &group.key == key)
    }

    /// Whether no entries were included.
    pub fn is_empty(&self) -> bool {
        self.entries == 0
    }
}

/// Puts each entry, with its rounded time, into the groups `grouping` says,
/// then groups each group again by `then_by`.
fn group(
    entries: &[(&Entry, Duration)],
    grouping: Grouping,
    then_by: Option<Grouping>,
) -> Vec<Group> {
    let mut buckets: BTreeMap<GroupKey, Vec<(&Entry, Duration)>> = BTreeMap::new();
    for &(entry, time) in entries {
        for key in grouping.keys(entry) {
            buckets.entry(key).or_default().push((entry, time));
        }
    }
    buckets
        .into_iter()
        .map(|(key, members)| Group {
            key,
            total: members.iter().map(|(_, time)| *time).sum(),
            entries: members.len(),
            subgroups: match then_by {
                Some(inner) => group(&members, inner, None),
                None => Vec::new(),
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHEET: &str = "\
2026-11-02 Mon
09:00-10:30 acme/website Header #design
10:40-10:50 acme/website Call
1h internal Planning
2026-11-03 Tue
2h acme/app Checkout #review #design
2026-11-10 Tue
45m acme/website Fixes
";

    fn report(options: &ReportOptions) -> Report {
        Report::build(&Timesheet::parse(SHEET).unwrap(), options)
    }

    fn by(grouping: Grouping) -> ReportOptions {
        ReportOptions {
            grouping,
            ..ReportOptions::default()
        }
    }

    fn totals(report: &Report) -> Vec<(String, u32)> {
        report
            .groups
            .iter()
            .map(|group| (group.key.to_string(), group.total.minutes()))
            .collect()
    }

    #[test]
    fn groups_by_project_in_order() {
        let report = report(&ReportOptions::default());
        assert_eq!(
            totals(&report),
            [
                ("acme/app".to_string(), 120),
                ("acme/website".to_string(), 145),
                ("internal".to_string(), 60)
            ]
        );
        assert_eq!(report.total.minutes(), 325);
        assert_eq!(report.entries, 5);
    }

    #[test]
    fn groups_entries_by_week() {
        let report = report(&by(Grouping::Week));
        assert_eq!(report.groups.len(), 2);
        assert_eq!(report.groups[0].total.minutes(), 280);
        assert_eq!(report.groups[1].total.minutes(), 45);
    }

    #[test]
    fn counts_an_entry_once_in_the_total_by_tag() {
        let report = report(&by(Grouping::Tag));
        assert_eq!(
            totals(&report),
            [
                ("#design".to_string(), 210),
                ("#review".to_string(), 120),
                ("(untagged)".to_string(), 115)
            ]
        );
        assert_eq!(report.total.minutes(), 325);
    }

    #[test]
    fn groups_each_group_again() {
        let options = ReportOptions {
            then_by: Some(Grouping::Project),
            ..by(Grouping::Day)
        };
        let report = report(&options);
        let first = &report.groups[0];
        assert_eq!(first.key.to_string(), "Mon 2 Nov 2026");
        assert_eq!(first.subgroups.len(), 2);
        assert_eq!(first.subgroups[0].total.minutes(), 100);
    }

    #[test]
    fn rounds_each_entry_before_adding_up() {
        let options = ReportOptions {
            rounding: Rounding::Up(Duration::from_minutes(15)),
            ..ReportOptions::default()
        };
        let report = report(&options);
        let website = report
            .group(&GroupKey::Project("acme/website".parse().unwrap()))
            .unwrap();
        assert_eq!(website.total.minutes(), 90 + 15 + 45);
    }

    #[test]
    fn covers_the_filters_dates_or_the_entries() {
        assert_eq!(
            report(&ReportOptions::default()).range.unwrap().to_string(),
            "2026-11-02..2026-11-10"
        );
        let options = ReportOptions {
            filter: Filter::new().within("2026-11-01..2026-11-07".parse().unwrap()),
            ..ReportOptions::default()
        };
        let report = report(&options);
        assert_eq!(report.range.unwrap().to_string(), "2026-11-01..2026-11-07");
        assert_eq!(report.entries, 4);
    }

    #[test]
    fn rounds_each_entry_before_adding_them_up() {
        let sheet =
            Timesheet::parse("2026-11-02\n10m internal\n10m internal\n10m internal\n").unwrap();
        let options = ReportOptions {
            rounding: Rounding::Up(Duration::from_minutes(15)),
            ..ReportOptions::default()
        };
        let report = Report::build(&sheet, &options);
        assert_eq!(report.total, Duration::from_minutes(45));
        assert_eq!(report.groups[0].total, Duration::from_minutes(45));
    }
}
