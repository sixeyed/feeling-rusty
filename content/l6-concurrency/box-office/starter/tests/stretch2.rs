mod common;

use std::sync::{Arc, Mutex};
use std::thread;

use common::within_two_seconds;
use l6_box_office::stretch1::sell_best_available;
use l6_box_office::{sell, serve, SaleError, SeatingPlan, Ticket};

type Plan = Arc<Mutex<SeatingPlan>>;

fn nothing() {}

/// A plan with A1 already sold to Ada, and poisoned: a window took the lock
/// and then panicked, on purpose, while it held the guard, before changing
/// anything.
fn a_plan_a_window_panicked_over() -> Plan {
    let plan = Arc::new(Mutex::new(SeatingPlan::new(&[
        "A1", "A2", "A3", "B1", "B2",
    ])));
    plan.lock().unwrap().issue(Ticket::new("A1", "Ada"));
    let window = Arc::clone(&plan);
    let jammed = thread::spawn(move || {
        let _seats = window.lock().unwrap();
        panic!("the ticket printer at window 3 jammed");
    })
    .join();
    assert!(jammed.is_err(), "the window should have panicked");
    assert!(plan.is_poisoned(), "the plan should be poisoned");
    plan
}

/// Runs `sales` on the plan, on a thread of its own, and gives up after two
/// seconds.
fn after_the_panic<T: Send + 'static>(sales: impl FnOnce(&Plan) -> T + Send + 'static) -> T {
    let plan = a_plan_a_window_panicked_over();
    within_two_seconds("the sales after the jam", move || sales(&plan))
}

#[test]
fn a_window_still_sells_after_another_window_panicked() {
    let (b1, z9) = after_the_panic(|plan| {
        (
            sell(plan, Ticket::new("B1", "Bo")),
            sell(plan, Ticket::new("Z9", "Cy")),
        )
    });
    assert_eq!(b1, Ok(()));
    assert_eq!(z9, Err(SaleError::NoSuchSeat));
}

#[test]
fn a_seat_sold_before_the_panic_stays_sold() {
    let a1 = after_the_panic(|plan| sell(plan, Ticket::new("A1", "Bo")));
    assert_eq!(a1, Err(SaleError::AlreadySold));
}

#[test]
fn best_available_still_sells_after_a_panic() {
    let best = after_the_panic(|plan| sell_best_available(plan, "Cy", nothing));
    assert_eq!(best, Ok("A2".to_string()));
}

#[test]
fn every_window_keeps_selling_after_a_panic() {
    let results = after_the_panic(|plan| {
        serve(
            plan,
            vec![
                vec![Ticket::new("A2", "Bo"), Ticket::new("A3", "Bo")],
                vec![Ticket::new("B1", "Cy")],
                vec![Ticket::new("A1", "Di")],
            ],
        )
    });
    assert_eq!(
        results,
        [
            vec![Ok(()), Ok(())],
            vec![Ok(())],
            vec![Err(SaleError::AlreadySold)],
        ]
    );
}

#[test]
fn a_sale_after_the_panic_is_seen_by_the_next_window() {
    let (bo, cy, di) = after_the_panic(|plan| {
        (
            sell(plan, Ticket::new("B2", "Bo")),
            sell(plan, Ticket::new("B2", "Cy")),
            sell_best_available(plan, "Di", nothing),
        )
    });
    assert_eq!(bo, Ok(()));
    assert_eq!(cy, Err(SaleError::AlreadySold));
    assert_eq!(di, Ok("A2".to_string()));
}
