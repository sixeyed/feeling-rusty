//! Messages from the line: a run of signal codes, one byte each.

use crate::{Signal, UnknownCode};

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
    for (position, &byte) in message.iter().enumerate() {
        match Signal::from_code(byte) {
            Ok(signal) => signals.push(signal),
            Err(UnknownCode(code)) => return Err(BadByte { position, code }),
        }
    }
    Ok(signals)
}
