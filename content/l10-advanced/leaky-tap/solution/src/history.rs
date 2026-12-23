//! A long run of hourly readings, oldest first, for looking back over.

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
        self.litres.iter().rposition(|&reading| reading > litres)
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
        self.litres.swap(a, b);
    }
}
