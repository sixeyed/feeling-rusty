//! The board in the control room: where every bus was last seen.

use std::collections::BTreeMap;

use crate::Position;

/// The latest position of every bus that has reported.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Board {
    latest: BTreeMap<u32, Position>,
    reports: usize,
}

impl Board {
    /// A board with no buses on it.
    pub fn new() -> Board {
        Board::default()
    }

    /// Puts a report on the board, in place of any earlier one from the
    /// same bus.
    pub fn record(&mut self, position: Position) {
        self.latest.insert(position.bus, position);
        self.reports += 1;
    }

    /// Where bus `bus` was last seen, if it has reported at all.
    pub fn where_is(&self, bus: u32) -> Option<&Position> {
        self.latest.get(&bus)
    }

    /// The fleet numbers of every bus on the board, lowest first.
    pub fn buses(&self) -> Vec<u32> {
        self.latest.keys().copied().collect()
    }

    /// How many reports the board has taken, counting every one a bus has
    /// replaced since.
    pub fn reports(&self) -> usize {
        self.reports
    }
}

/// Builds a board from positions already collected, in the order they were
/// reported.
pub fn replay(positions: impl IntoIterator<Item = Position>) -> Board {
    let mut board = Board::new();
    for position in positions {
        board.record(position);
    }
    board
}
