//! Stretch 2, default features: serde is turned off.

mod common;
mod probe;

use common::manifest;
use geo::Point;
use l8_route_planner::Route;
use probe::serialisable;

#[test]
fn the_serde_feature_is_off_by_default() {
    assert!(!serde_is_on());
}

#[test]
fn serde_is_an_optional_dependency_of_both_packages() {
    for file in ["Cargo.toml", "crates/geo/Cargo.toml"] {
        let m = manifest(file);
        assert!(
            m.says("dependencies.serde.optional", "true"),
            "{file} should make serde an optional dependency"
        );
    }
}

#[test]
fn a_point_is_not_serialisable_by_default() {
    assert!(
        !serialisable!(Point),
        "geo::Point implements Serialize in a build that didn't ask for serde"
    );
}

#[test]
fn a_route_is_not_serialisable_by_default() {
    assert!(
        !serialisable!(Route),
        "Route implements Serialize in a build that didn't ask for serde"
    );
}

#[test]
fn distances_work_without_serde() {
    assert_eq!(geo::distance(Point::new(0, 0), Point::new(0, 996)), 1000.0);
}

/// Whether this build has the serde feature, as a function so the assertion isn't on a constant.
fn serde_is_on() -> bool {
    cfg!(feature = "serde")
}
