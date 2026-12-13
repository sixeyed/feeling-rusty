//! The staff rota for Larkspur Café, which opens every day of the week. A
//! rota gives each day's shift to one person on the staff.

use chrono::NaiveDate;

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
    todo!("give the seven days from {first_day} to {staff:?}, in turn")
}
