mod common;

use std::cell::Cell;
use std::sync::{Arc, Mutex};
use std::thread;

use common::within_two_seconds;
use l6_canal_lock::stretch1::{raise, Chamber, Occupied};
use l6_canal_lock::Level;

type Shared = Arc<Mutex<Chamber>>;

/// A sluice that works on a thread of its own, as a real one would: it takes
/// the chamber's mutex, notes which boat is in the chamber, fills it, and
/// lets go. Calling it waits until the sluice's thread has finished, and
/// returns the boat it saw.
fn fill_on_the_sluice_thread(chamber: &Shared) -> Option<String> {
    let chamber = Arc::clone(chamber);
    thread::spawn(move || {
        let mut inside = chamber.lock().unwrap();
        let boat = inside.boat().map(str::to_string);
        inside.fill();
        boat
    })
    .join()
    .expect("the sluice's thread panicked")
}

/// What happened when a boat was raised: what `raise` said, whether the
/// sluice was called, and the boat the sluice saw in the chamber.
type Raised = (Result<(), Occupied>, bool, Option<String>);

/// Raises `boat` through `chamber` with a sluice on a thread of its own.
fn raise_with_the_sluice(chamber: &Shared, boat: &str) -> Raised {
    let called = Cell::new(false);
    let saw = Cell::new(None);
    let raised = raise(chamber, boat, || {
        called.set(true);
        saw.set(fill_on_the_sluice_thread(chamber));
    });
    (raised, called.get(), saw.into_inner())
}

#[test]
fn a_boat_is_raised_by_a_sluice_on_its_own_thread() {
    let ((raised, called, saw), chamber) = within_two_seconds(
        "Ada to be raised",
        "is the sluice's thread waiting for a mutex the raise is holding?",
        || {
            let chamber = Arc::new(Mutex::new(Chamber::new()));
            let raised = raise_with_the_sluice(&chamber, "Ada");
            let chamber = chamber.lock().unwrap();
            let after = (
                chamber.raised().to_vec(),
                chamber.boat().map(str::to_string),
                chamber.level(),
            );
            (raised, after)
        },
    );
    assert_eq!(raised, Ok(()));
    assert!(called, "raise should call the sluice to fill the chamber");
    assert_eq!(
        saw.as_deref(),
        Some("Ada"),
        "Ada should be in the chamber while it fills"
    );
    assert_eq!(chamber, (vec!["Ada".to_string()], None, Level::Low));
}

#[test]
fn a_sluice_on_the_same_thread_can_fill_the_chamber_too() {
    let (raised, saw) = within_two_seconds(
        "Bo to be raised",
        "is the sluice taking a mutex this same thread already holds?",
        || {
            let chamber = Mutex::new(Chamber::new());
            let saw = Cell::new(None);
            let raised = raise(&chamber, "Bo", || {
                let mut inside = chamber.lock().unwrap();
                // Some(the boat in the chamber), once the sluice is called.
                saw.set(Some(inside.boat().map(str::to_string)));
                inside.fill();
            });
            (raised, saw.into_inner())
        },
    );
    assert_eq!(raised, Ok(()));
    let saw = saw.expect("raise should call the sluice to fill the chamber");
    assert_eq!(
        saw.as_deref(),
        Some("Bo"),
        "Bo should be in the chamber while it fills"
    );
}

#[test]
fn a_second_boat_is_turned_away_while_the_chamber_fills() {
    let (ada, bo, raised) = within_two_seconds(
        "Ada to be raised while Bo asks to come in",
        "is Bo waiting for a mutex that Ada's raise is holding while the chamber fills?",
        || {
            let chamber = Arc::new(Mutex::new(Chamber::new()));
            let bo = Cell::new(None);
            let ada = raise(&chamber, "Ada", || {
                // While Ada is in the chamber, Bo asks to come in, on a
                // thread of his own, and the sluice waits for his answer.
                let bo_chamber = Arc::clone(&chamber);
                let answer = thread::spawn(move || {
                    let sluice_called = Cell::new(false);
                    let raised = raise(&bo_chamber, "Bo", || sluice_called.set(true));
                    (raised, sluice_called.get())
                })
                .join()
                .expect("Bo's thread panicked");
                bo.set(Some(answer));
                fill_on_the_sluice_thread(&chamber);
            });
            let raised = chamber.lock().unwrap().raised().to_vec();
            (ada, bo.into_inner(), raised)
        },
    );
    assert_eq!(ada, Ok(()));
    let (bo, bo_sluice_called) = bo.expect("raise should call the sluice to fill the chamber");
    assert_eq!(
        bo,
        Err(Occupied("Ada".to_string())),
        "Bo should be told Ada is in the chamber"
    );
    assert!(!bo_sluice_called, "Bo's sluice should not be called");
    assert_eq!(raised, ["Ada"]);
}

#[test]
fn boats_are_raised_one_after_another() {
    let (each, raised) = within_two_seconds(
        "three boats to be raised",
        "is the sluice's thread waiting for a mutex the raise is holding?",
        || {
            let chamber = Arc::new(Mutex::new(Chamber::new()));
            let each: Vec<_> = ["Ada", "Bo", "Cy"]
                .into_iter()
                .map(|boat| raise_with_the_sluice(&chamber, boat))
                .collect();
            let raised = chamber.lock().unwrap().raised().to_vec();
            (each, raised)
        },
    );
    for ((raised, called, saw), boat) in each.into_iter().zip(["Ada", "Bo", "Cy"]) {
        assert_eq!(raised, Ok(()));
        assert!(called, "raise should call the sluice to fill the chamber");
        assert_eq!(
            saw.as_deref(),
            Some(boat),
            "{boat} should be in the chamber while it fills"
        );
    }
    assert_eq!(raised, ["Ada", "Bo", "Cy"]);
}

#[test]
fn a_boat_cannot_come_into_an_occupied_chamber() {
    let (raised, sluice_called, boat) = within_two_seconds(
        "Ada to be turned away",
        "is the raise waiting for a mutex it already holds?",
        || {
            let chamber = Mutex::new(Chamber::new());
            chamber.lock().unwrap().enter("Di").unwrap();
            let sluice_called = Cell::new(false);
            let raised = raise(&chamber, "Ada", || sluice_called.set(true));
            let boat = chamber.lock().unwrap().boat().map(str::to_string);
            (raised, sluice_called.get(), boat)
        },
    );
    assert_eq!(raised, Err(Occupied("Di".to_string())));
    assert!(!sluice_called, "the sluice should not be called");
    assert_eq!(boat.as_deref(), Some("Di"));
}
