//! Core: the geometry is a crate of its own, `geo`, in a workspace with the planner.

mod common;

use common::manifest;
use geo::{distance, Point};
use l8_route_planner::{Route, Stop, DEPOT};

#[test]
fn distance_is_rounded_to_the_nearest_ten_metres() {
    assert_eq!(distance(DEPOT, Point::new(120, 35)), 130.0);
    assert_eq!(distance(DEPOT, Point::new(1003, 0)), 1000.0);
}

#[test]
fn distance_is_the_same_both_ways() {
    let bakery = Point::new(-420, 615);
    let florist = Point::new(310, -95);
    assert_eq!(distance(bakery, florist), distance(florist, bakery));
}

#[test]
fn a_route_adds_up_its_legs_from_the_depot() {
    let mut route = Route::new();
    route.add(Stop::new("Bakery", Point::new(120, 35)));
    route.add(Stop::new("Florist", Point::new(120, 1038)));
    assert_eq!(route.legs(), vec![130.0, 1000.0]);
    assert_eq!(route.total_distance(), 1130.0);
}

#[test]
fn the_planner_is_the_root_of_a_workspace() {
    let root = manifest("Cargo.toml");
    assert!(
        root.has("workspace"),
        "{} has no [workspace] table",
        root.file()
    );
    assert!(root.says("package.name", "l8-route-planner"));
}

#[test]
fn geo_is_a_package_of_its_own_in_crates_geo() {
    let geo = manifest("crates/geo/Cargo.toml");
    assert!(
        geo.says("package.name", "geo"),
        "{} should name its package geo",
        geo.file()
    );
}
