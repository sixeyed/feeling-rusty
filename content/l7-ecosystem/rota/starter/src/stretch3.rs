//! The days the café is closed, from the old rota program.

use chrono::NaiveDate;
use lazy_static::lazy_static;
use std::collections::HashSet;

/// The closed days, one to a line, as the owner wrote them.
const CLOSED: &str = "\
2026-12-25
2026-12-26
2027-01-01
";

lazy_static! {
    /// Every day the café is closed, in the order they're listed.
    pub static ref CLOSED_DAYS: Vec<NaiveDate> = CLOSED
        .lines()
        .map(|line| line.parse().expect("every line of CLOSED is a date"))
        .collect();

    /// The same days, for looking one up.
    static ref CLOSED_SET: HashSet<NaiveDate> = CLOSED_DAYS.iter().copied().collect();
}

/// Whether the café is closed on `day`.
pub fn is_closed(day: NaiveDate) -> bool {
    CLOSED_SET.contains(&day)
}
