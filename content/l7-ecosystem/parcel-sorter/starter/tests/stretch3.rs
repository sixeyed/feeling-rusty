use l7_parcel_sorter::stretch3::{load_vans, Van};
use std::collections::BTreeMap;

/// Bays as the sorter returns them: each bay's parcel ids, in belt order.
fn bays(entries: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    entries
        .iter()
        .map(|(bay, ids)| {
            (
                bay.to_string(),
                ids.iter().map(|id| id.to_string()).collect(),
            )
        })
        .collect()
}

/// What's on each shelf, as text that's easy to compare.
fn shelves(van: &Van) -> Vec<(char, Vec<&str>)> {
    van.shelves
        .iter()
        .map(|(shelf, ids)| (*shelf, ids.iter().map(|id| id.as_str()).collect()))
        .collect()
}

#[test]
fn eight_stops_go_two_to_a_shelf_in_delivery_order() {
    let vans = load_vans(&bays(&[(
        "A3",
        &["P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8"],
    )]));
    assert_eq!(
        shelves(&vans[0]),
        [
            ('A', vec!["P1", "P2"]),
            ('B', vec!["P3", "P4"]),
            ('C', vec!["P5", "P6"]),
            ('D', vec!["P7", "P8"]),
        ]
    );
}

#[test]
fn six_stops_are_shared_out_over_four_shelves() {
    let vans = load_vans(&bays(&[("C1", &["P1", "P2", "P3", "P4", "P5", "P6"])]));
    assert_eq!(
        shelves(&vans[0]),
        [
            ('A', vec!["P1", "P2"]),
            ('B', vec!["P3"]),
            ('C', vec!["P4", "P5"]),
            ('D', vec!["P6"]),
        ]
    );
}

#[test]
fn a_round_of_one_goes_on_shelf_a() {
    let vans = load_vans(&bays(&[("HV", &["P9"])]));
    assert_eq!(shelves(&vans[0]), [('A', vec!["P9"])]);
}

#[test]
fn every_bay_gets_a_van_in_bay_order() {
    let vans = load_vans(&bays(&[
        ("C2", &["P4", "P5"]),
        ("A3", &["P1", "P2", "P3"]),
        ("HV", &["P6"]),
    ]));
    let order: Vec<&str> = vans.iter().map(|van| van.bay.as_str()).collect();
    assert_eq!(order, ["A3", "C2", "HV"]);
    let loaded: usize = vans
        .iter()
        .map(|van| van.shelves.values().map(Vec::len).sum::<usize>())
        .sum();
    assert_eq!(loaded, 6, "every parcel should be on a shelf");
}

#[test]
fn the_manifest_numbers_stops_from_one() {
    let vans = load_vans(&bays(&[("A4", &["P1", "P2", "P3", "P4", "P5"])]));
    assert_eq!(
        vans[0].manifest,
        [
            "stop 1: P1, shelf A",
            "stop 2: P2, shelf A",
            "stop 3: P3, shelf B",
            "stop 4: P4, shelf C",
            "stop 5: P5, shelf D",
        ]
    );
}
