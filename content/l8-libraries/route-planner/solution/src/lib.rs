//! Spindle's route planner: the stops on a rider's run and how far it is.

use geo::{distance, Point};

/// Whole minutes to ride from one point to another, from the dispatch team's eta crate.
#[cfg(feature = "eta")]
pub use eta::minutes;

/// Where every run starts and ends: the depot, at the origin of the city grid.
pub const DEPOT: Point = Point::new(0, 0);

/// A drop on a run: who it's for and where they are.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Stop {
    /// The customer's name, as it goes on the rider's sheet.
    pub name: String,
    /// Where the drop is.
    pub at: Point,
}

impl Stop {
    /// A drop for `name` at `at`.
    pub fn new(name: impl Into<String>, at: Point) -> Self {
        Self {
            name: name.into(),
            at,
        }
    }
}

/// A rider's run: out from the depot to each stop in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Route {
    stops: Vec<Stop>,
}

impl Route {
    /// A run with no stops yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a stop at the end of the run.
    pub fn add(&mut self, stop: Stop) {
        self.stops.push(stop);
    }

    /// The stops, in the order they're ridden.
    pub fn stops(&self) -> &[Stop] {
        &self.stops
    }

    /// The length of each leg in metres, rounded as `distance` rounds: the depot to the first
    /// stop, then each stop to the next.
    pub fn legs(&self) -> Vec<f64> {
        let mut from = DEPOT;
        let mut legs = Vec::with_capacity(self.stops.len());
        for stop in &self.stops {
            legs.push(distance(from, stop.at));
            from = stop.at;
        }
        legs
    }

    /// The whole run in metres: the sum of the legs.
    pub fn total_distance(&self) -> f64 {
        self.legs().iter().sum()
    }
}
