//! A week at a glance from an hourline timesheet: the hours on each day of
//! one week, for the dashboard on the office wall.

use hourline_core::{Date, Duration, Filter, Timesheet, Weekday};

/// The entries in the week that starts on `monday`, narrowed by `filter`'s
/// project and tag. The week's dates replace the filter's own.
pub fn week(sheet: &Timesheet, monday: Date, filter: &Filter) -> Timesheet {
    let week = Filter {
        from: Some(monday),
        to: Some(monday.add_days(6)),
        ..filter.clone()
    };
    sheet.filter(&week)
}

/// The time on each day of the week, Monday first.
pub fn by_day(sheet: &Timesheet) -> [Duration; 7] {
    let mut days = [Duration::ZERO; 7];
    for entry in sheet {
        days[usize::from(entry.date.weekday().days_from_monday())] += entry.duration();
    }
    days
}

/// The heading of a day's column.
pub fn heading(day: Weekday) -> &'static str {
    match day {
        Weekday::Monday => "Mo",
        Weekday::Tuesday => "Tu",
        Weekday::Wednesday => "We",
        Weekday::Thursday => "Th",
        Weekday::Friday => "Fr",
        Weekday::Saturday => "Sa",
        Weekday::Sunday => "Su",
    }
}

/// What the dashboard is showing, for its title bar: `acme, #review`, or
/// `everything`.
pub fn caption(filter: &Filter) -> String {
    let Filter {
        from,
        to,
        project,
        tag,
    } = filter;
    let mut parts = Vec::new();
    if let Some(project) = project {
        parts.push(project.clone());
    }
    if let Some(tag) = tag {
        parts.push(format!("#{tag}"));
    }
    match (from, to) {
        (Some(from), Some(to)) => parts.push(format!("{from} to {to}")),
        (Some(from), None) => parts.push(format!("from {from}")),
        (None, Some(to)) => parts.push(format!("until {to}")),
        (None, None) => {}
    }
    if parts.is_empty() {
        "everything".to_string()
    } else {
        parts.join(", ")
    }
}

/// The dates the timesheet covers, for the dashboard's footer.
pub fn footer(sheet: &Timesheet) -> String {
    match sheet.dates() {
        Some(range) => format!("{} to {}", range.start().long(), range.end().long()),
        None => "nothing logged yet".to_string(),
    }
}
