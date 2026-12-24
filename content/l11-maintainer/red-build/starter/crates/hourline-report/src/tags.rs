//! Totals by tag, for `hourline tags`.

use hourline_core::{Duration, Tag, Timesheet};

/// One tag's share of a timesheet: how many entries have it, and their time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagTotal {
    /// The tag.
    pub tag: Tag,
    /// How many entries have the tag.
    pub entries: usize,
    /// The time those entries add up to.
    pub total: Duration,
}

/// Every tag in `sheet`, in alphabetical order, with how many entries have
/// it and the time they add up to. An entry with two tags counts towards
/// both, and an entry with none towards neither.
///
/// ```
/// use hourline_core::Timesheet;
/// use hourline_report::tag_totals;
///
/// let sheet = Timesheet::parse("2026-11-02\n1h internal #review\n30m acme/app #bug #review\n")?;
/// let totals = tag_totals(&sheet);
/// assert_eq!(totals[0].tag.name(), "bug");
/// assert_eq!(totals[1].tag.name(), "review");
/// assert_eq!(totals[1].entries, 2);
/// assert_eq!(totals[1].total.to_string(), "1h 30m");
/// # Ok::<(), hourline_core::ParseError>(())
/// ```
pub fn tag_totals(sheet: &Timesheet) -> Vec<TagTotal> {
    // Every (tag, time) pair, sorted by tag so that each tag's are together.
    let mut tagged: Vec<(&Tag, Duration)> = Vec::new();
    for entry in sheet.entries() {
        for tag in &entry.tags {
            tagged.push((tag, entry.duration()));
        }
    }
    tagged.sort_by(|a, b| a.0.cmp(b.0));

    let mut totals = Vec::new();
    for group in tagged.chunk_by(|a, b| a.0 == b.0) {
        let mut total = Duration::ZERO;
        for (_, duration) in group {
            total += *duration;
        }
        totals.push(TagTotal {
            tag: group[0].0.clone(),
            entries: group.len(),
            total: total,
        });
    }
    return totals;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_an_entry_once_for_each_of_its_tags() {
        let sheet =
            Timesheet::parse("2026-11-02\n1h internal #review #admin\n2h acme/app #review\n")
                .unwrap();
        let totals = tag_totals(&sheet);
        assert_eq!(totals.len(), 2);
        assert_eq!(totals[1].tag.name(), "review");
        assert_eq!(totals[1].entries, 2);
        assert_eq!(totals[1].total, Duration::from_minutes(180));
    }

    #[test]
    fn a_timesheet_without_tags_has_no_totals() {
        let sheet = Timesheet::parse("2026-11-02\n1h internal\n").unwrap();
        assert!(tag_totals(&sheet).is_empty());
    }
}
