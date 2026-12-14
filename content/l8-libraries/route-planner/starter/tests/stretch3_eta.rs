//! Stretch 3, with the eta feature: eta is in the build, and the planner still rounds.

#![cfg(feature = "eta")]

use geo::Point;
use l8_route_planner::{minutes, Route, Stop, DEPOT};

#[test]
fn minutes_come_from_the_exact_distance() {
    // 1,001 metres is just over four minutes' riding, so five; rounded to 1,000 it would be four.
    assert_eq!(minutes(DEPOT, Point::new(1001, 0)), 5);
    assert_eq!(minutes(DEPOT, Point::new(500, 0)), 2);
}

#[test]
fn distance_still_rounds_when_eta_is_in_the_build() {
    assert_eq!(geo::distance(DEPOT, Point::new(1003, 0)), 1000.0);
}

#[test]
fn a_route_still_rounds_each_leg_when_eta_is_in_the_build() {
    let mut route = Route::new();
    route.add(Stop::new("Chemist", Point::new(1003, 0)));
    route.add(Stop::new("Library", Point::new(1003, 125)));
    assert_eq!(route.legs(), vec![1000.0, 130.0]);
}
