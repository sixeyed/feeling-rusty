//! The staff rota for Larkspur Café, which opens every day of the week. A
//! rota gives each day's shift to one person on the staff.

use chrono::{Datelike, Days, NaiveDate, ParseError, Weekday};
use rand::seq::SliceRandom;
use rand::Rng;
use std::fmt::Write;

pub mod stretch3;

/// One day's shift, and who works it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shift {
    pub date: NaiveDate,
    pub person: String,
}

/// The seven days starting at `first_day`, one shift each, given to the
/// staff in the order they're listed and round again from the first. With
/// no staff there are no shifts.
pub fn week_of_shifts(first_day: NaiveDate, staff: &[&str]) -> Vec<Shift> {
    first_day
        .iter_days()
        .take(7)
        .zip(staff.iter().cycle())
        .map(|(date, person)| Shift {
            date,
            person: person.to_string(),
        })
        .collect()
}

/// Reads a date written as the café writes them, such as `2026-12-14`.
pub fn parse_day(text: &str) -> Result<NaiveDate, ParseError> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
}

/// The Monday on or before `day`, or `None` if that's before the first
/// date `NaiveDate` can hold.
pub fn monday_of(day: NaiveDate) -> Option<NaiveDate> {
    let since_monday = day.weekday().num_days_from_monday();
    day.checked_sub_days(Days::new(u64::from(since_monday)))
}

/// Whether `day` is a Saturday or a Sunday.
pub fn is_weekend(day: NaiveDate) -> bool {
    matches!(day.weekday(), Weekday::Sat | Weekday::Sun)
}

/// The rota as text: one line for each shift, the date then the person,
/// with ` (weekend)` after the weekend ones.
pub fn rota_text(shifts: &[Shift]) -> String {
    let mut text = String::new();
    for shift in shifts {
        let weekend = if is_weekend(shift.date) {
            " (weekend)"
        } else {
            ""
        };
        // Writing to a String can't fail.
        let _ = writeln!(text, "{} {}{weekend}", shift.date, shift.person);
    }
    text
}

/// A week of shifts like `week_of_shifts`, with the staff taken in an order
/// shuffled by `rng`, so who gets which day comes from the generator.
pub fn shuffled_week(first_day: NaiveDate, staff: &[&str], rng: &mut impl Rng) -> Vec<Shift> {
    let mut order = staff.to_vec();
    order.shuffle(rng);
    week_of_shifts(first_day, &order)
}
