//! Signals on a stretch of railway, and the one-byte codes the line uses to
//! send them to the signal box.

pub mod stretch1;
pub mod stretch2;

/// What a signal tells the driver, listed from the most restrictive to the
/// least. Each variant's value is its code on the line, so `signal as u8`
/// gives the byte to send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// Stop at the signal.
    Stop = 0,
    /// Move slowly into a siding or yard.
    Shunt = 4,
    /// The next signal is at Stop.
    Caution = 1,
    /// The next signal is at Caution.
    DoubleCaution = 2,
    /// The line ahead is clear.
    Clear = 3,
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
    Signal::Shunt,
];

impl Signal {
    /// Decodes a byte from the line, or returns `UnknownCode` if no signal
    /// has that code.
    pub fn from_code(code: u8) -> Result<Signal, UnknownCode> {
        match BY_CODE.get(code as usize) {
            Some(signal) => Ok(*signal),
            None => Err(UnknownCode(code)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_code_decodes_to_shunt() {
        assert_eq!(Signal::from_code(4), Ok(Signal::Shunt));
    }

    #[test]
    fn every_signal_in_the_table_sits_at_its_own_code() {
        for (code, signal) in BY_CODE.iter().enumerate() {
            assert_eq!(*signal as usize, code);
        }
    }
}
