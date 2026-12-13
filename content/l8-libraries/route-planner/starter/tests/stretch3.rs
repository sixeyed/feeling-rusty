//! Stretch 3, default features: geo's features only add.

mod common;

use common::manifest;
use geo::Point;
use l8_route_planner::{Route, Stop};

#[test]
fn the_eta_feature_is_off_by_default() {
    assert!(!eta_is_on());
}

#[test]
fn eta_is_an_optional_dependency_of_the_planner() {
    let root = manifest("Cargo.toml");
    assert!(
        root.says("dependencies.eta.optional", "true"),
        "{} should make eta an optional dependency",
        root.file()
    );
}

#[test]
fn a_route_rounds_each_leg() {
    let mut route = Route::new();
    route.add(Stop::new("Chemist", Point::new(1003, 0)));
    route.add(Stop::new("Library", Point::new(1003, 125)));
    assert_eq!(route.legs(), vec![1000.0, 130.0]);
}

#[test]
fn geo_has_no_feature_that_takes_something_away() {
    let geo = manifest("crates/geo/Cargo.toml");
    assert!(
        !geo.has("features.no-rounding"),
        "{} still has the no-rounding feature",
        geo.file()
    );
}

#[test]
fn geo_has_a_precise_feature() {
    let geo = manifest("crates/geo/Cargo.toml");
    assert!(
        geo.has("features.precise"),
        "{} has no precise feature",
        geo.file()
    );
}

#[test]
fn eta_asks_geo_for_precise() {
    let path = ["eta/Cargo.toml", "crates/eta/Cargo.toml"]
        .into_iter()
        .find(|file| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(file)
                .exists()
        })
        .expect("eta's Cargo.toml should be in eta/ or crates/eta/");
    let eta = manifest(path);
    assert!(
        eta.lists("dependencies.geo.features", "precise"),
        "{} should ask geo for its precise feature",
        eta.file()
    );
}

/// Whether this build has the eta feature, as a function so the assertion isn't on a constant.
fn eta_is_on() -> bool {
    cfg!(feature = "eta")
}
