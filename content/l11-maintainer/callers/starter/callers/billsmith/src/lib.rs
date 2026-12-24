//! Invoice lines from hourline timesheets.
//!
//! billsmith reads the timesheets people already keep for hourline and
//! turns one client's month into the lines of an invoice. Time on the clock
//! is billed in quarter hours, rounded up; an amount is billed as written.
//! Anything tagged `#unbilled` is left off.

mod rules;

pub use rules::Billable;

use hourline_core::{DateRange, Duration, Entry, Filter, Logged, Timesheet};

/// How finely time on the clock is billed.
pub const BILLING_STEP: Duration = Duration::from_minutes(15);

/// One line of an invoice: a project, and the time billed against it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The project, as hourline writes it: `acme/website`.
    pub project: String,
    /// The time billed.
    pub time: Duration,
}

/// The entries for `client` in `period`, billable or not.
pub fn for_client(sheet: &Timesheet, client: &str, period: DateRange) -> Timesheet {
    let filter = Filter {
        from: Some(period.start()),
        to: Some(period.end()),
        project: Some(client.to_string()),
        tag: None,
    };
    sheet.filter(&filter)
}

/// The time to bill for one entry.
pub fn billed(entry: &Entry) -> Duration {
    match entry.logged {
        Logged::Span { start, end } => start.until(end).unwrap_or_default().round_up(BILLING_STEP),
        Logged::Amount(time) => time,
    }
}

/// The invoice for `client` in `period`: a line for each project, in the
/// order hourline sorts them, with unbilled time left off.
pub fn invoice(sheet: &Timesheet, client: &str, period: DateRange) -> Vec<Line> {
    let billable = for_client(sheet, client, period).select(&Billable);
    billable
        .projects()
        .into_iter()
        .map(|project| Line {
            project: project.to_string(),
            time: billable
                .entries()
                .iter()
                .filter(|entry| &entry.project == project)
                .map(billed)
                .sum(),
        })
        .collect()
}

/// The dates an invoice covers, from its first entry to its last.
pub fn covers(sheet: &Timesheet) -> Option<DateRange> {
    sheet.dates()
}

/// Everyone's timesheets for a client as one, in date order, for a single
/// invoice. Each entry keeps its own date and line.
pub fn combine(sheets: &[Timesheet]) -> Timesheet {
    let mut entries: Vec<Entry> = Vec::new();
    for sheet in sheets {
        entries.extend(sheet.entries().iter().cloned());
    }
    entries.sort_by_key(|entry| entry.date);
    Timesheet::from_entries(entries)
}
