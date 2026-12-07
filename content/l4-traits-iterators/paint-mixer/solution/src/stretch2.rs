//! The order desk: colours typed in as hex text, like `#ff8800`, and order
//! lines like `#ff8800 5` for five litres of that colour.

use std::num::ParseIntError;
use std::str::FromStr;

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

/// One channel's value from its two hex digits.
fn channel(pair: &str) -> u8 {
    // `from_str` has already checked that both characters are hex digits,
    // so this can't fail. If it does, the check is wrong: that's a bug.
    u8::from_str_radix(pair, 16).expect("two hex digits")
}

impl FromStr for Rgb {
    type Err = ParseColourError;

    /// A colour from hex text: `#` and six hex digits, two for each channel,
    /// in either case.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let digits = s.strip_prefix('#').ok_or(ParseColourError::MissingHash)?;
        for c in digits.chars() {
            if !c.is_ascii_hexdigit() {
                return Err(ParseColourError::BadDigit(c));
            }
        }
        // Every character is an ASCII hex digit now, so the length in bytes
        // is the number of digits, and slicing at any byte is safe.
        if digits.len() != 6 {
            return Err(ParseColourError::WrongLength(digits.len()));
        }
        Ok(Rgb {
            r: channel(&digits[0..2]),
            g: channel(&digits[2..4]),
            b: channel(&digits[4..6]),
        })
    }
}

impl From<ParseColourError> for OrderError {
    fn from(error: ParseColourError) -> Self {
        OrderError::Colour(error)
    }
}

impl From<ParseIntError> for OrderError {
    fn from(error: ParseIntError) -> Self {
        OrderError::Litres(error)
    }
}

/// Reads an order line: a hex colour, a space, and a whole number of
/// litres, as in `#ff8800 5`. Anything after the litres is ignored.
pub fn read_order(line: &str) -> Result<Tin, OrderError> {
    let mut words = line.split_whitespace();
    // A missing word reads as "", which fails to parse with the right error.
    let colour = words.next().unwrap_or("").parse::<Rgb>()?;
    let litres = words.next().unwrap_or("").parse::<u32>()?;
    Ok(Tin { colour, litres })
}
