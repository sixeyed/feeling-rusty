//! Journey times for Spindle's riders, from the dispatch team.

use geo::{distance, Point};

/// How far a rider goes in a minute, in metres: 15 km/h.
pub const METRES_PER_MINUTE: f64 = 250.0;

/// Whole minutes to ride from `from` to `to`, rounded up. It needs the exact distance, which is
/// why this crate turns on geo's `no-rounding` feature.
pub fn minutes(from: Point, to: Point) -> u32 {
    (distance(from, to) / METRES_PER_MINUTE).ceil() as u32
}
