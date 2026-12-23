//! Late-bus alerts for the controller, from both depots at once.

use tokio_stream::{Stream, StreamExt};

use crate::Position;

/// An alert that a bus is running late.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Late {
    /// The bus's fleet number.
    pub bus: u32,
    /// The stop it reported from.
    pub stop: String,
    /// How many minutes behind the timetable it was.
    pub minutes: u32,
}

impl From<Position> for Late {
    fn from(position: Position) -> Late {
        Late {
            bus: position.bus,
            stop: position.stop,
            minutes: position.minutes_late,
        }
    }
}

/// Alerts for every bus at least `threshold` minutes late, from both depots'
/// feeds as their positions arrive, until the first position from either
/// that was reported at or after `until`.
pub fn late_buses<N, S>(
    north: N,
    south: S,
    threshold: u32,
    until: u32,
) -> impl Stream<Item = Late> + Unpin
where
    N: Stream<Item = Position> + Unpin,
    S: Stream<Item = Position> + Unpin,
{
    north
        .merge(south)
        .take_while(move |position| position.at < until)
        .filter(move |position| position.minutes_late >= threshold)
        .map(Late::from)
}
