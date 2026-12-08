//! Paint mixer: the colour code behind a paint shop's mixing machine.
//!
//! A colour is an `Rgb`: three channels of 0 to 255. Colours arrive as
//! tuples, packed codes from the old till and hex text like `#ff8800`, and
//! the standard conversion traits turn each of them into an `Rgb`.

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

/// A colour, as red, green and blue channels of 0 to 255.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl From<(u8, u8, u8)> for Rgb {
    /// A colour from a `(red, green, blue)` tuple.
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Rgb { r, g, b }
    }
}

impl From<Rgb> for u32 {
    /// The packed code the mixing machine stores: `0xRRGGBB`.
    fn from(colour: Rgb) -> Self {
        // Each channel moves up into its own byte: red to the top of the
        // three, then green, and blue stays at the bottom.
        (u32::from(colour.r) << 16) | (u32::from(colour.g) << 8) | u32::from(colour.b)
    }
}

/// Halfway between two channel values, rounding down.
fn halfway(x: u8, y: u8) -> u8 {
    // Added as u16 so that 255 + 255 doesn't overflow; half of it always
    // fits back in a u8.
    ((u16::from(x) + u16::from(y)) / 2) as u8
}

/// Equal parts of two colours: each channel is the average of the two,
/// rounding down. Either colour can be anything that converts into an `Rgb`.
pub fn mix<A, B>(a: A, b: B) -> Rgb
where
    A: Into<Rgb>,
    B: Into<Rgb>,
{
    let a: Rgb = a.into();
    let b: Rgb = b.into();
    Rgb {
        r: halfway(a.r, b.r),
        g: halfway(a.g, b.g),
        b: halfway(a.b, b.b),
    }
}

/// A darker version of a colour: equal parts of it and black.
pub fn shade(base: Rgb) -> Rgb {
    mix(base, (0, 0, 0))
}

/// A lighter version of a colour: equal parts of it and white.
pub fn tint(base: Rgb) -> Rgb {
    let white: Rgb = (255, 255, 255).into();
    mix(base, white)
}

/// The packed code for a colour, to send to the machine.
pub fn machine_code(colour: Rgb) -> u32 {
    colour.into()
}
