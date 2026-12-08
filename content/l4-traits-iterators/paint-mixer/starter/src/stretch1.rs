//! The old till: it saved every colour as a packed code, `0xRRGGBB`, in a
//! `u32`. A `u32` can hold numbers bigger than `0xffffff`, and those aren't
//! colours.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch1;`.

use crate::Rgb;

/// The largest packed code that is a colour: white.
pub const LARGEST_CODE: u32 = 0xff_ff_ff;

/// A packed code too big to be a colour. It holds the code.
#[derive(Debug, PartialEq, Eq)]
pub struct OutOfRange(pub u32);

// The conversion from a packed code to an `Rgb` goes here.

/// Every colour from the till's list of codes, in order. Stops at the first
/// code that isn't a colour and returns its error.
pub fn from_till(codes: &[u32]) -> Result<Vec<Rgb>, OutOfRange> {
    let mut colours = Vec::new();
    for code in codes {
        let colour: Rgb = (*code).try_into()?;
        colours.push(colour);
    }
    Ok(colours)
}
