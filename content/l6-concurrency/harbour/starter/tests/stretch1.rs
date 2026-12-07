use l6_harbour::{sail_in, start_crane, unload, unload_all, Container};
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
             does the unloading stop when the channel closes?"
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
fn unload_all_takes_everything_the_ship_brought() {
    let cargo = manifest("AUR", 7);
    let expected = cargo.clone();
    let landed = within_two_seconds("everything from a ship of seven", move || {
        let (quay, ship) = sail_in(cargo);
        let landed = unload_all(quay);
        ship.join().unwrap();
        landed
    });
    assert_eq!(landed, expected);
}

#[test]
fn unload_all_works_for_a_ship_of_any_size() {
    for size in [0, 1, 2, 5, 12] {
        let cargo = manifest("BEL", size);
        let expected = cargo.clone();
        let landed = within_two_seconds("everything from a ship", move || {
            let (quay, ship) = sail_in(cargo);
            let landed = unload_all(quay);
            ship.join().unwrap();
            landed
        });
        assert_eq!(landed, expected, "a ship of {size} containers");
    }
}

#[test]
fn unload_all_takes_whatever_unload_left() {
    let cargo = manifest("COR", 5);
    let expected = cargo.clone();
    let rest = within_two_seconds("the rest of a ship of five", move || {
        let (tx, rx) = mpsc::channel();
        for container in cargo {
            tx.send(container).unwrap();
        }
        drop(tx);
        unload(&rx, 2);
        unload_all(rx)
    });
    assert_eq!(rest, expected[2..]);
}

#[test]
fn a_crane_works_on_a_thread_of_its_own_until_the_quay_closes() {
    let cargo = manifest("DOR", 3);
    let expected = cargo.clone();
    let (landed, crane_thread, caller) =
        within_two_seconds("a crane that started before the ship", move || {
            let (tx, rx) = mpsc::channel();
            let crane = start_crane(rx);
            let crane_thread = crane.thread().id();
            for container in cargo {
                tx.send(container).unwrap();
            }
            drop(tx);
            (crane.join().unwrap(), crane_thread, thread::current().id())
        });
    assert_eq!(landed, expected);
    assert_ne!(
        crane_thread, caller,
        "the crane's handle is for the calling thread"
    );
}

#[test]
fn a_crane_finishes_when_the_ship_has_gone() {
    let cargo = manifest("AUR", 6);
    let expected = cargo.clone();
    let landed = within_two_seconds("a crane unloading a ship of six", move || {
        let (quay, ship) = sail_in(cargo);
        let crane = start_crane(quay);
        ship.join().unwrap();
        crane.join().unwrap()
    });
    assert_eq!(landed, expected);
}

#[test]
fn a_crane_on_a_quay_nobody_sends_to_finishes_with_nothing() {
    let landed = within_two_seconds("a crane with nothing to unload", || {
        let (tx, rx) = mpsc::channel::<Container>();
        let crane = start_crane(rx);
        drop(tx);
        crane.join().unwrap()
    });
    assert!(landed.is_empty());
}
