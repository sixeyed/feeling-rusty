//! The tide gauge on Merrow Point pier writes down the height of the water
//! every so often, one reading to a line. This crate reads those lines and
//! writes a report on them.

use std::io::{self, BufRead};

/// One line from the gauge: the time it was taken, such as `06:15`, and the
/// height of the water in metres above chart datum.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub time: String,
    pub metres: f64,
}

/// Reads the gauge's readings, one to a line, in order. Blank lines and lines
/// that start with `#` are skipped. A line that isn't a time and a height is an
/// `InvalidData` error naming its line number, and reading stops there.
pub fn read_readings(input: impl BufRead) -> io::Result<Vec<Reading>> {
    let _ = input;
    todo!("read each line of the input and turn it into a Reading")
}
