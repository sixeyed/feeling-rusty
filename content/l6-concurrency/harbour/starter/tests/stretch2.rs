use l6_harbour::{harbour, Container};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Barrier, Mutex};
use std::thread::{self, ThreadId};
use std::time::Duration;

/// Runs `work` on a thread of its own and waits up to two seconds for its
/// answer, so a test that would wait for ever fails quickly instead.
fn within_two_seconds<T: Send + 'static>(
    waiting_for: &str,
    question: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(work());
    });
    match receiver.recv_timeout(Duration::from_secs(2)) {
        Ok(answer) => answer,
        Err(RecvTimeoutError::Timeout) => {
            panic!("still waiting after 2 seconds for {waiting_for}: {question}")
        }
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the thread running {waiting_for} panicked before answering")
        }
    }
}

const UNLOADING: &str = "the harbour to finish unloading";
const A_SENDER: &str = "is a sender still alive?";

fn manifest(ship: &str, count: u32) -> Vec<Container> {
    let ports = ["Leeds", "Derby", "York"];
    (1..=count)
        .map(|n| Container::new(&format!("{ship}-{n}"), 10 + n, ports[n as usize % 3]))
        .collect()
}

fn nothing() {}

/// The containers from one ship, in the order they landed.
fn from_ship(landed: &[Container], ship: &str) -> Vec<Container> {
    let prefix = format!("{ship}-");
    landed
        .iter()
        .filter(|container| container.id.starts_with(&prefix))
        .cloned()
        .collect()
}

#[test]
fn one_ship_lands_its_whole_manifest_in_order() {
    let cargo = manifest("AUR", 5);
    let expected = cargo.clone();
    let landed = within_two_seconds(UNLOADING, A_SENDER, move || harbour(vec![cargo], nothing));
    assert_eq!(landed, expected);
}

#[test]
fn every_container_from_every_ship_lands_once() {
    let ships = vec![manifest("AUR", 4), manifest("BEL", 6), manifest("COR", 3)];
    let mut expected: Vec<Container> = ships.iter().flatten().cloned().collect();
    let mut landed = within_two_seconds(UNLOADING, A_SENDER, move || harbour(ships, nothing));
    // Ships unload at the same time, so their containers can land in any
    // interleaving: compare them sorted.
    landed.sort();
    expected.sort();
    assert_eq!(landed, expected);
}

#[test]
fn each_ships_containers_land_in_the_order_it_sent_them() {
    let ships = vec![manifest("AUR", 5), manifest("BEL", 5), manifest("COR", 5)];
    let expected = ships.clone();
    let landed = within_two_seconds(UNLOADING, A_SENDER, move || harbour(ships, nothing));
    for (ship, cargo) in ["AUR", "BEL", "COR"].into_iter().zip(expected) {
        assert_eq!(from_ship(&landed, ship), cargo, "ship {ship}'s containers");
    }
}

#[test]
fn an_empty_ship_lands_nothing_and_the_others_still_unload() {
    let ships = vec![Vec::new(), manifest("BEL", 2), Vec::new()];
    let expected = manifest("BEL", 2);
    let landed = within_two_seconds(UNLOADING, A_SENDER, move || harbour(ships, nothing));
    assert_eq!(landed, expected);
}

#[test]
fn a_harbour_with_no_ships_lands_nothing() {
    let landed = within_two_seconds(UNLOADING, A_SENDER, || harbour(Vec::new(), nothing));
    assert!(landed.is_empty());
}

/// The signal for the next test: each of its three ships' threads records its
/// id and then waits at the barrier, which lets them all through only once all
/// three are waiting there.
static ALONGSIDE: Mutex<Vec<ThreadId>> = Mutex::new(Vec::new());
static ALL_THREE_ALONGSIDE: Barrier = Barrier::new(3);

fn wait_for_all_three_ships() {
    ALONGSIDE.lock().unwrap().push(thread::current().id());
    ALL_THREE_ALONGSIDE.wait();
}

#[test]
fn every_ship_is_alongside_at_once_on_a_thread_of_its_own() {
    let ships = vec![manifest("AUR", 2), manifest("BEL", 2), manifest("COR", 2)];
    let (landed, caller) = within_two_seconds(
        "three ships that each wait until all three are alongside",
        "is a sender still alive, or is a ship waiting for one that hasn't sailed?",
        move || {
            let landed = harbour(ships, wait_for_all_three_ships);
            (landed, thread::current().id())
        },
    );
    assert_eq!(landed.len(), 6);
    let alongside = ALONGSIDE.lock().unwrap().clone();
    assert_eq!(
        alongside.len(),
        3,
        "alongside should be called once by each ship's thread"
    );
    for (i, ship) in alongside.iter().enumerate() {
        assert_ne!(
            *ship, caller,
            "alongside should be called on the ship's own thread"
        );
        assert!(
            !alongside[i + 1..].contains(ship),
            "two ships shared a thread"
        );
    }
}
