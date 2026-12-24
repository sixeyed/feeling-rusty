//! Comments 4 and 5: a `Gap` borrows its entries, and `gaps` returns an
//! iterator.

use hourline_core::{Duration, Gap, Timesheet};

fn sheet() -> Timesheet {
    Timesheet::parse(
        "2026-11-02 Mon\n\
         09:00-10:30  acme/website  Header layout\n\
         10:45-12:15  acme/website  Header layout  #design\n\
         13:00-14:00  internal      Planning\n\
         2026-11-03 Tue\n\
         09:00-12:30  bramble/api   Pagination\n\
         13:30-15:00  acme/website  Review with the client\n",
    )
    .expect("a valid timesheet")
}

#[test]
fn a_gap_borrows_its_entries_from_the_timesheet() {
    let sheet = sheet();
    let gap: Gap<'_> = sheet.gaps().next().expect("a gap on Monday morning");
    assert!(
        std::ptr::eq(gap.before, &sheet.entries()[0]),
        "`before` should be the timesheet's own first entry, not a copy of it"
    );
    assert!(
        std::ptr::eq(gap.after, &sheet.entries()[1]),
        "`after` should be the timesheet's own second entry, not a copy of it"
    );
}

#[test]
fn gaps_come_one_at_a_time_in_order() {
    let sheet = sheet();
    let mut gaps = sheet.gaps();
    let mut next = || {
        let gap: Gap<'_> = gaps.next()?;
        Some(format!("{} {}-{}", gap.date, gap.start, gap.end))
    };
    assert_eq!(next().as_deref(), Some("2026-11-02 10:30-10:45"));
    assert_eq!(next().as_deref(), Some("2026-11-02 12:15-13:00"));
    assert_eq!(next().as_deref(), Some("2026-11-03 12:30-13:30"));
    assert_eq!(next(), None);
}

#[test]
fn callers_choose_what_to_keep() {
    let sheet = sheet();
    let long: Vec<Gap<'_>> = sheet
        .gaps()
        .filter(|gap| gap.duration() >= Duration::from_minutes(30))
        .collect();
    assert_eq!(long.len(), 2);
    assert!(long[0].after.has_tag("design") || long[0].before.has_tag("design"));
    let total: Duration = sheet.gaps().map(|gap| gap.duration()).sum();
    assert_eq!(total, Duration::from_minutes(120));
}

/// Takes any iterator of gaps, as a caller in another crate might.
fn lines_either_side<'a>(gaps: impl Iterator<Item = Gap<'a>>) -> Vec<(usize, usize)> {
    gaps.map(|gap| (gap.before.line, gap.after.line)).collect()
}

#[test]
fn gaps_can_be_handed_on_as_an_iterator() {
    let sheet = sheet();
    assert_eq!(lines_either_side(sheet.gaps()), [(2, 3), (3, 4), (6, 7)]);
}
