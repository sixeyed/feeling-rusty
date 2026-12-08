mod common;

use std::cell::{Cell, RefCell};
use std::sync::Barrier;
use std::thread;

use common::within_two_seconds;
use l6_canal_lock::{go_down, go_up, Gates};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
}

use Direction::{Down, Up};

/// Sends `boat` through the chamber in `direction`.
fn travel(direction: Direction, gates: &Gates, boat: &str, between: &dyn Fn()) {
    match direction {
        Up => go_up(gates, boat, between),
        Down => go_down(gates, boat, between),
    }
}

fn nothing() {}

/// The boats that have gone through each gate, upper first.
fn passed(gates: &Gates) -> (Vec<String>, Vec<String>) {
    (
        gates.upper.lock().unwrap().passed().to_vec(),
        gates.lower.lock().unwrap().passed().to_vec(),
    )
}

/// Sends one boat through the chamber on its own and finds out which gate's
/// mutex it holds when it calls `between`: from inside `between`, the test
/// tries each gate's mutex with `try_lock`, which never waits, and the one it
/// can't take is the one the boat holds.
fn gate_held_at_between(direction: Direction) -> &'static str {
    let calls = within_two_seconds(
        "one boat to go through the chamber on its own",
        "does a boat wait for a gate it already holds?",
        move || {
            let gates = Gates::new();
            let calls = RefCell::new(Vec::new());
            travel(direction, &gates, "Ada", &|| {
                let upper_held = gates.upper.try_lock().is_err();
                let lower_held = gates.lower.try_lock().is_err();
                calls.borrow_mut().push((upper_held, lower_held));
            });
            calls.into_inner()
        },
    );
    let name = match direction {
        Up => "go_up",
        Down => "go_down",
    };
    assert_eq!(
        calls.len(),
        1,
        "{name} should call between once, after taking one gate's mutex and before taking the other's"
    );
    match calls[0] {
        (true, false) => "upper",
        (false, true) => "lower",
        (false, false) => {
            panic!("{name} should call between while it holds one gate's mutex, not before")
        }
        (true, true) => {
            panic!("{name} should call between before it takes the second gate's mutex")
        }
    }
}

/// Sends `up` up and `down` down at the same time, each on a thread of its
/// own, and returns the boats that went through each gate, upper first.
///
/// If the two boats hold different gates' mutexes when they call `between`,
/// each one's `between` waits at a `Barrier` until the other is there too, so
/// both have taken their first gate before either tries for its second. If
/// they hold the same gate's mutex, the second boat can't get to `between`
/// until the first has gone through, so there's nothing to wait for, and
/// `between` does nothing.
fn up_and_down_at_once(up: &'static str, down: &'static str) -> (Vec<String>, Vec<String>) {
    let meet = gate_held_at_between(Up) != gate_held_at_between(Down);
    within_two_seconds(
        "both boats to pass",
        "has each boat taken one gate's mutex and stopped, waiting for the other's?",
        move || {
            let gates = Gates::new();
            let both_in_between = Barrier::new(2);
            thread::scope(|s| {
                for (direction, boat) in [(Up, up), (Down, down)] {
                    let gates = &gates;
                    let both_in_between = &both_in_between;
                    s.spawn(move || {
                        let first_call = Cell::new(true);
                        travel(direction, gates, boat, &|| {
                            if meet && first_call.get() {
                                first_call.set(false);
                                both_in_between.wait();
                            }
                        });
                    });
                }
            });
            passed(&gates)
        },
    )
}

#[test]
fn a_boat_going_up_passes_through_both_gates() {
    let (upper, lower) = within_two_seconds(
        "one boat to go up",
        "does a boat wait for a gate it already holds?",
        || {
            let gates = Gates::new();
            go_up(&gates, "Ada", nothing);
            passed(&gates)
        },
    );
    assert_eq!(upper, ["Ada"]);
    assert_eq!(lower, ["Ada"]);
}

#[test]
fn a_boat_going_down_passes_through_both_gates() {
    let (upper, lower) = within_two_seconds(
        "two boats to go down, one after the other",
        "does a boat wait for a gate it already holds?",
        || {
            let gates = Gates::new();
            go_down(&gates, "Bo", nothing);
            go_down(&gates, "Cy", nothing);
            passed(&gates)
        },
    );
    assert_eq!(upper, ["Bo", "Cy"]);
    assert_eq!(lower, ["Bo", "Cy"]);
}

#[test]
fn each_passage_calls_between_holding_one_gate() {
    gate_held_at_between(Up);
    gate_held_at_between(Down);
}

#[test]
fn a_boat_going_up_and_one_going_down_both_get_through() {
    let (upper, lower) = up_and_down_at_once("Ada", "Bo");
    for gate in [&upper, &lower] {
        assert_eq!(gate.len(), 2, "both boats should go through both gates");
        assert!(gate.contains(&"Ada".to_string()));
        assert!(gate.contains(&"Bo".to_string()));
    }
}

#[test]
fn both_gates_see_the_boats_in_the_same_order() {
    let (upper, lower) = up_and_down_at_once("Cy", "Di");
    assert_eq!(
        upper, lower,
        "the boats went through the two gates in different orders, so both were in the chamber at once"
    );
}
