//! Points on the city grid and the distances between them.

use serde::{Deserialize, Serialize};

/// A place on the city grid, in whole metres east and north of the depot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    /// Metres east of the depot; west is negative.
    pub east: i32,
    /// Metres north of the depot; south is negative.
    pub north: i32,
}

impl Point {
    /// The point `east` metres east and `north` metres north of the depot.
    pub const fn new(east: i32, north: i32) -> Self {
        Self { east, north }
    }
}

/// The straight-line distance from `from` to `to` in metres, rounded to the nearest 10 metres,
/// which is as close as a rider's sheet needs. With the `no-rounding` feature it isn't rounded.
pub fn distance(from: Point, to: Point) -> f64 {
    let east = f64::from(to.east) - f64::from(from.east);
    let north = f64::from(to.north) - f64::from(from.north);
    let exact = east.hypot(north);
    if cfg!(feature = "no-rounding") {
        exact
    } else {
        (exact / 10.0).round() * 10.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_is_no_distance_from_itself() {
        let shop = Point::new(250, -40);
        assert_eq!(distance(shop, shop), 0.0);
    }

    #[test]
    fn a_short_hop_rounds_down() {
        assert_eq!(distance(Point::new(0, 0), Point::new(3, 4)), 10.0);
    }
}
