//! The order desk: colours typed in as hex text, like `#ff8800`, and order
//! lines like `#ff8800 5` for five litres of that colour.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch2;`.
//! Leave `read_order` as it is: the conversions it relies on are what's
//! missing.

use std::num::ParseIntError;

use crate::Rgb;

/// Why some text isn't a hex colour.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseColourError {
    /// The text doesn't start with `#`.
    MissingHash,
    /// A character after the `#` isn't a hex digit. Holds the first one.
    BadDigit(char),
    /// The digits are all hex, but there aren't six of them. Holds how many
    /// there are.
    WrongLength(usize),
}

/// Why an order line couldn't be read.
#[derive(Debug, PartialEq, Eq)]
pub enum OrderError {
    /// The colour isn't a hex colour.
    Colour(ParseColourError),
    /// The number of litres isn't a whole number.
    Litres(ParseIntError),
}

/// One order: a colour and how many litres of it.
#[derive(Debug, PartialEq, Eq)]
pub struct Tin {
    pub colour: Rgb,
    pub litres: u32,
}

// Reading an `Rgb` from hex text goes here, and so do the conversions that
// `read_order` needs between error types.

/// Reads an order line: a hex colour, a space, and a whole number of
/// litres, as in `#ff8800 5`. Anything after the litres is ignored.
pub fn read_order(line: &str) -> Result<Tin, OrderError> {
    let mut words = line.split_whitespace();
    // A missing word reads as "", which fails to parse with the right error.
    let colour = words.next().unwrap_or("").parse::<Rgb>()?;
    let litres = words.next().unwrap_or("").parse::<u32>()?;
    Ok(Tin { colour, litres })
}
