use l6_harbour::{deliver, sail_in, unload, Container};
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
             is something waiting for a container that will never come?"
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
fn deliver_sends_every_container_in_order() {
    let cargo = manifest("AUR", 4);
    let (tx, rx) = mpsc::channel();
    let left_aboard = deliver(&tx, cargo.clone());
    assert!(
        left_aboard.is_empty(),
        "the quay was open, so nothing should be left aboard"
    );
    drop(tx);
    let mut landed = Vec::new();
    while let Ok(container) = rx.recv() {
        landed.push(container);
    }
    assert_eq!(landed, cargo);
}

#[test]
fn deliver_keeps_everything_aboard_when_the_quay_has_closed() {
    let cargo = manifest("BEL", 3);
    let (tx, rx) = mpsc::channel();
    drop(rx);
    assert_eq!(deliver(&tx, cargo.clone()), cargo);
}

#[test]
fn sail_in_brings_the_manifest_ashore_in_order() {
    let cargo = manifest("COR", 5);
    let expected = cargo.clone();
    let (landed, left_aboard) = within_two_seconds("a ship of five containers", move || {
        let (quay, ship) = sail_in(cargo);
        let mut landed = Vec::new();
        while let Ok(container) = quay.recv() {
            landed.push(container);
        }
        (landed, ship.join().unwrap())
    });
    assert_eq!(landed, expected);
    assert!(
        left_aboard.is_empty(),
        "the quay was open, so nothing should be left aboard"
    );
}

#[test]
fn the_ship_sails_on_a_thread_of_its_own() {
    let (ship_thread, caller) = within_two_seconds("a ship of one container", || {
        let (quay, ship) = sail_in(manifest("DOR", 1));
        let ship_thread = ship.thread().id();
        let _ = quay.recv();
        ship.join().unwrap();
        (ship_thread, thread::current().id())
    });
    assert_ne!(
        ship_thread, caller,
        "the ship's handle is for the thread that called sail_in"
    );
}

#[test]
fn unload_takes_as_many_as_it_is_asked_for_in_arrival_order() {
    let cargo = manifest("AUR", 4);
    let expected = cargo.clone();
    let (first_three, fourth) = within_two_seconds("three containers out of four", move || {
        let (tx, rx) = mpsc::channel();
        for container in cargo {
            tx.send(container).unwrap();
        }
        let first_three = unload(&rx, 3);
        (first_three, rx.recv().unwrap())
    });
    assert_eq!(first_three, expected[..3]);
    assert_eq!(
        fourth, expected[3],
        "unload took more than it was asked for"
    );
}

#[test]
fn unload_stops_early_when_every_sender_has_gone() {
    let cargo = manifest("BEL", 2);
    let expected = cargo.clone();
    let landed = within_two_seconds("five containers from a ship that brought two", move || {
        let (tx, rx) = mpsc::channel();
        for container in cargo {
            tx.send(container).unwrap();
        }
        drop(tx);
        unload(&rx, 5)
    });
    assert_eq!(landed, expected);
}

#[test]
fn unloading_none_takes_none_and_does_not_wait() {
    let landed = within_two_seconds("no containers at all", || {
        let (tx, rx) = mpsc::channel::<Container>();
        let landed = unload(&rx, 0);
        drop(tx);
        landed
    });
    assert!(landed.is_empty());
}
