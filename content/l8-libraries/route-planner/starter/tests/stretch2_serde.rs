//! Stretch 2, with the serde feature: points and routes go to JSON and back.

#![cfg(feature = "serde")]

use geo::Point;
use l8_route_planner::{Route, Stop};
use serde_json::json;

#[test]
fn a_point_is_written_with_east_and_north() {
    let written = serde_json::to_value(Point::new(120, -35)).unwrap();
    assert_eq!(written, json!({ "east": 120, "north": -35 }));
}

#[test]
fn a_point_reads_back_from_json() {
    let read: Point = serde_json::from_str(r#"{ "east": -40, "north": 615 }"#).unwrap();
    assert_eq!(read, Point::new(-40, 615));
}

#[test]
fn a_route_round_trips_through_json() {
    let mut route = Route::new();
    route.add(Stop::new("Bakery", Point::new(120, 35)));
    route.add(Stop::new("Florist", Point::new(120, 1038)));
    let text = serde_json::to_string(&route).unwrap();
    let back: Route = serde_json::from_str(&text).unwrap();
    assert_eq!(back, route);
    assert_eq!(back.total_distance(), 1130.0);
}
