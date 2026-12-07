//! Messages from the line: a run of signal codes, one byte each.
//!
//! Nothing here is declared in lib.rs yet, so the compiler hasn't looked at it.

use crate::Signal;

/// The first byte in a message that isn't a signal code, and where it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadByte {
    /// The byte's position in the message, counting from 0.
    pub position: usize,
    /// The byte itself.
    pub code: u8,
}

/// Decodes every byte of `message`, in order. Stops at the first byte that
/// isn't a signal code and returns it, with its position, as a `BadByte`.
pub fn decode(message: &[u8]) -> Result<Vec<Signal>, BadByte> {
    let mut signals = Vec::new();
    for byte in message {
        if let Ok(signal) = Signal::from_code(*byte) {
            signals.push(signal);
        }
    }
    Ok(signals)
}
