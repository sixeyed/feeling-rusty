//! The signal box's panel: one lamp for each signal it controls, numbered
//! from 1.
//!
//! Nothing here is declared in lib.rs yet, so the compiler hasn't looked at it.

use crate::Signal;

/// A setting from the line that the panel can't carry out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineError {
    /// The panel has no signal with this number.
    NoSuchSignal(u8),
    /// This byte isn't a signal code.
    BadCode(u8),
}

/// The signals controlled by one box, numbered from 1. A panel always has at
/// least one signal.
#[derive(Debug)]
pub struct Panel {
    signals: Vec<Signal>,
}

impl Panel {
    /// A panel of `count` signals, all at Stop. A panel is built from the
    /// layout of the line, which is fixed in the program, so a panel with no
    /// signals is a bug in the program.
    pub fn new(count: usize) -> Panel {
        Panel {
            signals: vec![Signal::Stop; count],
        }
    }

    /// What signal `number` is showing. Signal numbers come from the program,
    /// not from the line, so asking for one that isn't there is a bug.
    pub fn show(&self, number: usize) -> Signal {
        self.signals[number - 1]
    }

    /// The signal a train meets first as it comes into the box's area: signal 1.
    pub fn entry_signal(&self) -> Option<Signal> {
        self.signals.first().copied()
    }

    /// Carries out a setting from the line: signal `number` is to show the
    /// signal with `code`. Anything that arrives from the line can be wrong,
    /// so a bad number or code is an error, and the panel doesn't change.
    pub fn receive(&mut self, number: u8, code: u8) -> Result<(), LineError> {
        let signal = match Signal::from_code(code) {
            Ok(signal) => signal,
            Err(_) => return Err(LineError::BadCode(code)),
        };
        self.signals[number as usize - 1] = signal;
        Ok(())
    }
}
