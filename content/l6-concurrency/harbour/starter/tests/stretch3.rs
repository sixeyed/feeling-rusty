use l6_harbour::{fill_quay, work_the_quay, Container};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// Runs `work` on a thread of its own and waits up to two seconds for its
/// answer, so a test that would wait for ever fails quickly instead.
fn within_two_seconds<T: Send + 'static>(
    waiting_for: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(work());
    });
    match receiver.recv_timeout(Duration::from_secs(2)) {
        Ok(answer) => answer,
        Err(RecvTimeoutError::Timeout) => panic!(
            "still waiting after 2 seconds for {waiting_for}: \
             is a ship waiting for room on a full quay?"
        ),
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the thread running {waiting_for} panicked before answering")
        }
    }
}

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
    let (on_the_quay, left_aboard) =
        within_two_seconds("five containers on a quay for three", move || {
            let (quay, left_aboard) = fill_quay(3, cargo);
            let on_the_quay: Vec<Container> = quay.iter().collect();
            (on_the_quay, left_aboard)
        });
    assert_eq!(on_the_quay, expected[..3]);
    assert_eq!(left_aboard, expected[3..]);
}

#[test]
fn a_quay_with_room_for_everything_takes_everything() {
    let cargo = manifest("BEL", 4);
    let expected = cargo.clone();
    let (on_the_quay, left_aboard) =
        within_two_seconds("four containers on a quay for ten", move || {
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
    let (on_the_quay, left_aboard) =
        within_two_seconds("three containers on a quay for none", move || {
            let (quay, left_aboard) = fill_quay(0, cargo);
            let on_the_quay: Vec<Container> = quay.iter().collect();
            (on_the_quay, left_aboard)
        });
    assert!(on_the_quay.is_empty());
    assert_eq!(left_aboard, expected);
}

#[test]
fn a_ship_bigger_than_the_quay_is_unloaded_in_order() {
    let cargo = manifest("AUR", 9);
    let expected = cargo.clone();
    let landed = within_two_seconds(
        "a crane unloading nine containers through a quay for two",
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
        move || {
            let (tx, rx) = mpsc::sync_channel(0);
            work_the_quay(tx, rx, cargo)
        },
    );
    assert_eq!(landed, expected);
}

#[test]
fn an_empty_ship_lands_nothing() {
    let landed = within_two_seconds("a crane unloading an empty ship", || {
        let (tx, rx) = mpsc::sync_channel(3);
        work_the_quay(tx, rx, Vec::new())
    });
    assert!(landed.is_empty());
}
