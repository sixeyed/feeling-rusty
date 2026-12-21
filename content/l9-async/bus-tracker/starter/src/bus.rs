//! What a bus reports as it passes a stop.

/// One report from one bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    /// The bus's fleet number, painted on its side.
    pub bus: u32,
    /// The stop it has just passed.
    pub stop: String,
    /// When it passed the stop, in minutes past midnight: see [`clock`].
    pub at: u32,
    /// How far behind the timetable it is, in whole minutes. 0 is on time.
    pub minutes_late: u32,
}

impl Position {
    /// A report from bus `bus` at `stop`.
    pub fn new(bus: u32, stop: &str, at: u32, minutes_late: u32) -> Position {
        Position {
            bus,
            stop: stop.to_string(),
            at,
            minutes_late,
        }
    }
}

/// A time of day as minutes past midnight, so `clock(17, 30)` is 1050.
pub fn clock(hour: u32, minute: u32) -> u32 {
    hour * 60 + minute
}
