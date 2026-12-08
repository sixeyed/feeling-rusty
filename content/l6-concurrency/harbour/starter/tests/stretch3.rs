mod common;

use common::within_two_seconds;
use l6_harbour::{fill_quay, work_the_quay, Container};
use std::sync::mpsc;

const FULL_QUAY: &str = "is a ship waiting for room on a full quay?";

fn manifest(ship: &str, count: u32) -> Vec<Container> {
    let ports = ["Leeds", "Derby", "York"];
    (1..=count)
        .map(|n| Container::new(&format!("{ship}-{n}"), 10 + n, ports[n as usize % 3]))
        .collect()
}

#[test]
fn a_quay_takes_as_many_containers_as_it_has_room_for() {
    let cargo = manifest("AUR", 5);
    let expected = cargo.clone();
    let (on_the_quay, left_aboard) = within_two_seconds(
        "five containers on a quay for three",
        FULL_QUAY,
        move || {
            let (quay, left_aboard) = fill_quay(3, cargo);
            let on_the_quay: Vec<Container> = quay.iter().collect();
            (on_the_quay, left_aboard)
        },
    );
    assert_eq!(on_the_quay, expected[..3]);
    assert_eq!(left_aboard, expected[3..]);
}

#[test]
fn a_quay_with_room_for_everything_takes_everything() {
    let cargo = manifest("BEL", 4);
    let expected = cargo.clone();
    let (on_the_quay, left_aboard) =
        within_two_seconds("four containers on a quay for ten", FULL_QUAY, move || {
            let (quay, left_aboard) = fill_quay(10, cargo);
            let on_the_quay: Vec<Container> = quay.iter().collect();
            (on_the_quay, left_aboard)
        });
    assert_eq!(on_the_quay, expected);
    assert!(left_aboard.is_empty());
}

#[test]
fn a_quay_with_no_room_takes_nothing() {
    let cargo = manifest("COR", 3);
    let expected = cargo.clone();
    let (on_the_quay, left_aboard) = within_two_seconds(
        "three containers on a quay for none",
        FULL_QUAY,
        move || {
            let (quay, left_aboard) = fill_quay(0, cargo);
            let on_the_quay: Vec<Container> = quay.iter().collect();
            (on_the_quay, left_aboard)
        },
    );
    assert!(on_the_quay.is_empty());
    assert_eq!(left_aboard, expected);
}

#[test]
fn a_ship_bigger_than_the_quay_is_unloaded_in_order() {
    let cargo = manifest("AUR", 9);
    let expected = cargo.clone();
    let landed = within_two_seconds(
        "a crane unloading nine containers through a quay for two",
        FULL_QUAY,
        move || {
            let (tx, rx) = mpsc::sync_channel(2);
            work_the_quay(tx, rx, cargo)
        },
    );
    assert_eq!(landed, expected);
}

#[test]
fn a_quay_with_no_room_hands_each_container_straight_to_the_crane() {
    let cargo = manifest("BEL", 4);
    let expected = cargo.clone();
    let landed = within_two_seconds(
        "a crane unloading four containers through a quay for none",
        FULL_QUAY,
        move || {
            let (tx, rx) = mpsc::sync_channel(0);
            work_the_quay(tx, rx, cargo)
        },
    );
    assert_eq!(landed, expected);
}

#[test]
fn an_empty_ship_lands_nothing() {
    let landed = within_two_seconds("a crane unloading an empty ship", FULL_QUAY, || {
        let (tx, rx) = mpsc::sync_channel(3);
        work_the_quay(tx, rx, Vec::new())
    });
    assert!(landed.is_empty());
}
