//! The days the café is closed, from the old rota program.

use chrono::NaiveDate;
use std::collections::HashSet;
use std::sync::LazyLock;

/// The closed days, one to a line, as the owner wrote them.
const CLOSED: &str = "\
2026-12-25
2026-12-26
2027-01-01
";

/// Every day the café is closed, in the order they're listed.
pub static CLOSED_DAYS: LazyLock<Vec<NaiveDate>> = LazyLock::new(|| {
    CLOSED
        .lines()
        .map(|line| line.parse().expect("every line of CLOSED is a date"))
        .collect()
});

/// The same days, for looking one up.
static CLOSED_SET: LazyLock<HashSet<NaiveDate>> =
    LazyLock::new(|| CLOSED_DAYS.iter().copied().collect());

/// Whether the café is closed on `day`.
pub fn is_closed(day: NaiveDate) -> bool {
    CLOSED_SET.contains(&day)
}

/// The notice for the door on a closed day, such as `Closed on Friday 25
/// December`, or `None` if the café is open.
pub fn closed_notice(day: NaiveDate) -> Option<String> {
    is_closed(day).then(|| format!("Closed on {}", day.format("%A %-d %B")))
}
