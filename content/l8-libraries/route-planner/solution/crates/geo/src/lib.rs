//! Points on the city grid and the distances between them.
//!
//! Features:
//!
//! - `serde`: `Serialize` and `Deserialize` for [`Point`].
//! - `precise`: [`exact_distance`], for callers who need a distance that isn't rounded.

/// A place on the city grid, in whole metres east and north of the depot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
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
/// which is as close as a rider's sheet needs.
pub fn distance(from: Point, to: Point) -> f64 {
    (exact(from, to) / 10.0).round() * 10.0
}

/// The straight-line distance from `from` to `to` in metres, not rounded.
#[cfg(feature = "precise")]
pub fn exact_distance(from: Point, to: Point) -> f64 {
    exact(from, to)
}

fn exact(from: Point, to: Point) -> f64 {
    let east = f64::from(to.east) - f64::from(from.east);
    let north = f64::from(to.north) - f64::from(from.north);
    east.hypot(north)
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

    #[cfg(feature = "precise")]
    #[test]
    fn exact_distance_is_not_rounded() {
        assert_eq!(exact_distance(Point::new(0, 0), Point::new(3, 4)), 5.0);
    }
}
