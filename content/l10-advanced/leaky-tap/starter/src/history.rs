//! A long run of hourly readings, oldest first, for looking back over.

use std::mem;

/// Hourly readings in litres, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History {
    litres: Vec<u32>,
}

impl History {
    /// A history of these readings, oldest first.
    pub fn new(litres: Vec<u32>) -> History {
        History { litres }
    }

    /// The readings, oldest first.
    pub fn litres(&self) -> &[u32] {
        &self.litres
    }

    /// The position of the most recent reading above `litres`, or `None` if
    /// no reading is above it.
    pub fn last_above(&self, litres: u32) -> Option<usize> {
        if self.litres.is_empty() {
            return None;
        }
        let mut hour = self.litres.len() - 1;
        // SAFETY: the history isn't empty, so `hour` is its last reading and
        // the pointer is inside the vector.
        let mut reading = unsafe { self.litres.as_ptr().add(hour) };
        loop {
            // SAFETY: `reading` points to reading `hour`, inside the vector.
            if unsafe { reading.read() } > litres {
                return Some(hour);
            }
            // SAFETY: steps back one reading, which is still in the vector.
            reading = unsafe { reading.sub(1) };
            if hour == 0 {
                return None;
            }
            hour -= 1;
        }
    }

    /// Swaps the readings at positions `a` and `b`, for when the meter
    /// logged two hours the wrong way round.
    ///
    /// # Panics
    ///
    /// If `a` or `b` is past the end of the history.
    pub fn swap(&mut self, a: usize, b: usize) {
        let len = self.litres.len();
        assert!(
            a < len && b < len,
            "can't swap {a} and {b} in a history of {len} readings"
        );
        let start = self.litres.as_mut_ptr();
        // SAFETY: both positions were checked above, so both references are
        // to readings inside the vector.
        let (first, second) = unsafe { (&mut *start.add(a), &mut *start.add(b)) };
        mem::swap(first, second);
    }
}
