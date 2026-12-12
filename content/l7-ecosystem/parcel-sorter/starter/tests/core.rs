mod common;

use common::{bay_of, capture_log, depot, everything_about, lines_about, parcel};
use l7_parcel_sorter::HEAVY_BAY;
use log::{Level, LevelFilter};

#[test]
fn a_parcel_for_an_area_with_no_route_is_reported_at_warn() {
    let mut sorter = depot();
    let parcels = [parcel("P1001", "ZE1 0AA", 1_200)];
    let (bays, lines) = capture_log(LevelFilter::Debug, || sorter.sort(&parcels));
    assert_eq!(bay_of(&bays, "P1001"), None, "nothing serves area ZE");
    assert_eq!(
        lines_about(&lines, Level::Warn, "P1001").len(),
        1,
        "P1001 was set aside, so there should be one warn line naming it; the sorter logged:\n{}",
        everything_about(&lines, "P1001")
    );
}

#[test]
fn a_parcel_too_heavy_for_the_depot_is_reported_at_warn() {
    let mut sorter = depot();
    let parcels = [parcel("P1002", "LS6 2TQ", 31_500)];
    let (bays, lines) = capture_log(LevelFilter::Debug, || sorter.sort(&parcels));
    assert_eq!(
        bay_of(&bays, "P1002"),
        None,
        "31.5 kg is over the depot's limit"
    );
    assert_eq!(
        lines_about(&lines, Level::Warn, "P1002").len(),
        1,
        "P1002 was set aside, so there should be one warn line naming it; the sorter logged:\n{}",
        everything_about(&lines, "P1002")
    );
}

#[test]
fn a_parcel_in_a_bay_is_logged_at_debug_and_not_warned_about() {
    let mut sorter = depot();
    let parcels = [parcel("P1003", "HG1 4AW", 2_500)];
    let (bays, lines) = capture_log(LevelFilter::Debug, || sorter.sort(&parcels));
    assert_eq!(bay_of(&bays, "P1003").as_deref(), Some("C1"));
    assert!(
        lines_about(&lines, Level::Debug, "P1003")
            .iter()
            .any(|line| line.message.contains("C1")),
        "there should be a debug line naming P1003 and its bay, C1; the sorter logged:\n{}",
        everything_about(&lines, "P1003")
    );
    assert!(
        lines_about(&lines, Level::Warn, "P1003").is_empty(),
        "P1003 went in a bay, so nothing about it should be at warn; the sorter logged:\n{}",
        everything_about(&lines, "P1003")
    );
}

#[test]
fn every_parcel_is_in_a_bay_or_reported_at_warn() {
    let mut sorter = depot();
    let parcels = [
        parcel("P1011", "LS1 4DY", 800),
        parcel("P1012", "bd7 1dp", 12_500),
        parcel("P1013", "YO1 7HH", 0),
        parcel("P1014", "  HG2 8QP", 30_000),
        parcel("P1015", "1234", 3_000),
        parcel("P1016", "DN1 1AA", 4_000),
        parcel("P1017", "LS28 5RA", 42_000),
    ];
    let (bays, lines) = capture_log(LevelFilter::Debug, || sorter.sort(&parcels));
    for each in &parcels {
        let in_a_bay = bay_of(&bays, &each.id).is_some();
        let warned = !lines_about(&lines, Level::Warn, &each.id).is_empty();
        assert!(
            in_a_bay || warned,
            "{} is in no bay, and no warn line names it; the sorter logged:\n{}",
            each.id,
            everything_about(&lines, &each.id)
        );
    }
}

#[test]
fn every_parcel_one_person_can_lift_goes_to_its_areas_bay() {
    let mut sorter = depot();
    let parcels = [
        parcel("P1021", "LS6 1AA", 1),
        parcel("P1022", "BD1 2AB", 450),
        parcel("P1023", "HG3 1XY", 7_250),
        parcel("P1024", "YO8 9ZZ", 19_999),
        parcel("P1025", "LS17 6HR", 20_000),
    ];
    let expected = ["A3", "A4", "C1", "C2", "A3"];
    let (bays, lines) = capture_log(LevelFilter::Debug, || sorter.sort(&parcels));
    for (each, bay) in parcels.iter().zip(expected) {
        assert_eq!(
            bay_of(&bays, &each.id).as_deref(),
            Some(bay),
            "{} should be in bay {}; the sorter logged:\n{}",
            each.id,
            bay,
            everything_about(&lines, &each.id)
        );
    }
}

#[test]
fn parcels_that_take_two_people_go_to_the_heavy_bay() {
    let mut sorter = depot();
    let parcels = [
        parcel("P1031", "LS6 1AA", 20_001),
        parcel("P1032", "HG3 1XY", 25_000),
        parcel("P1033", "YO8 9ZZ", 30_000),
    ];
    let (bays, lines) = capture_log(LevelFilter::Debug, || sorter.sort(&parcels));
    for each in &parcels {
        assert_eq!(
            bay_of(&bays, &each.id).as_deref(),
            Some(HEAVY_BAY),
            "{} should be in the heavy bay; the sorter logged:\n{}",
            each.id,
            everything_about(&lines, &each.id)
        );
    }
}
