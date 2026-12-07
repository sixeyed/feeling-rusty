//! The old till: it saved every colour as a packed code, `0xRRGGBB`, in a
//! `u32`. A `u32` can hold numbers bigger than `0xffffff`, and those aren't
//! colours.

use crate::Rgb;

/// The largest packed code that is a colour: white.
pub const LARGEST_CODE: u32 = 0xff_ff_ff;

/// A packed code too big to be a colour. It holds the code.
#[derive(Debug, PartialEq, Eq)]
pub struct OutOfRange(pub u32);

impl TryFrom<u32> for Rgb {
    type Error = OutOfRange;

    /// The colour for a packed code, or `OutOfRange` if the code is bigger
    /// than `0xffffff`.
    fn try_from(code: u32) -> Result<Self, Self::Error> {
        if code > LARGEST_CODE {
            return Err(OutOfRange(code));
        }
        // Shift each channel's byte down to the bottom, then keep only that
        // byte. `as u8` keeps the lowest byte, which is exactly the channel.
        Ok(Rgb {
            r: (code >> 16) as u8,
            g: (code >> 8) as u8,
            b: code as u8,
        })
    }
}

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
