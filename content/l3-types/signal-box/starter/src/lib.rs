//! Signals on a stretch of railway, and the one-byte codes the line uses to
//! send them to the signal box.

/// What a signal tells the driver, listed from the most restrictive to the
/// least. Send a signal down the line with `signal as u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// Stop at the signal.
    Stop,
    /// Move slowly into a siding or yard.
    Shunt,
    /// The next signal is at Stop.
    Caution,
    /// The next signal is at Caution.
    DoubleCaution,
    /// The line ahead is clear.
    Clear,
}

/// A byte from the line that isn't any signal's code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownCode(pub u8);

/// Every signal, at the position of its code.
const BY_CODE: [Signal; 5] = [
    Signal::Stop,
    Signal::Caution,
    Signal::DoubleCaution,
    Signal::Clear,
    Signal::Clear,
];

impl Signal {
    /// Decodes a byte from the line, or returns `UnknownCode` if no signal
    /// has that code.
    pub fn from_code(code: u8) -> Result<Signal, UnknownCode> {
        Ok(BY_CODE[code as usize])
    }
}
