mod common;

use std::sync::{Arc, Mutex};

use common::within_two_seconds;
use l6_box_office::{serve, SaleError, SeatingPlan, Ticket};

type Results = Vec<Vec<Result<(), SaleError>>>;

fn the_stalls() -> Arc<Mutex<SeatingPlan>> {
    Arc::new(Mutex::new(SeatingPlan::new(&[
        "A1", "A2", "A3", "B1", "B2", "B3", "C1", "C2",
    ])))
}

/// Calls `serve` on a thread of its own, and gives up after two seconds.
fn open_windows(plan: &Arc<Mutex<SeatingPlan>>, windows: Vec<Vec<Ticket>>) -> Results {
    let plan = Arc::clone(plan);
    within_two_seconds("the windows to close", move || serve(&plan, windows))
}

#[test]
fn every_sale_ends_up_in_the_one_plan() {
    let plan = the_stalls();
    open_windows(
        &plan,
        vec![
            vec![Ticket::new("A1", "Ada"), Ticket::new("A2", "Ada")],
            vec![Ticket::new("B1", "Bo")],
            vec![Ticket::new("C1", "Cy"), Ticket::new("C2", "Cy")],
        ],
    );
    let seats = plan.lock().unwrap();
    assert_eq!(
        seats.tickets().len(),
        5,
        "every window's sales should be in the plan"
    );
    for seat in ["A1", "A2", "B1", "C1", "C2"] {
        assert!(
            !seats.is_free(seat),
            "{seat} was sold, but the plan has it free"
        );
    }
    assert!(seats.is_free("A3"));
}

#[test]
fn seats_left_counts_every_windows_sales() {
    let plan = the_stalls();
    open_windows(
        &plan,
        vec![
            vec![Ticket::new("A1", "Ada")],
            vec![Ticket::new("B1", "Bo"), Ticket::new("B2", "Bo")],
        ],
    );
    assert_eq!(plan.lock().unwrap().seats_left(), 5);
}

#[test]
fn a_seat_two_windows_both_want_is_sold_once() {
    let plan = the_stalls();
    let results = open_windows(
        &plan,
        vec![
            vec![Ticket::new("B2", "Ada")],
            vec![Ticket::new("B2", "Bo")],
        ],
    );
    let sold = results.iter().flatten().filter(|r| r.is_ok()).count();
    let refused = results
        .iter()
        .flatten()
        .filter(|r| **r == Err(SaleError::AlreadySold))
        .count();
    assert_eq!(sold, 1, "B2 should be sold to one buyer, not {sold}");
    assert_eq!(refused, 1, "the other window should be told B2 is sold");
    let seats = plan.lock().unwrap();
    assert_eq!(seats.tickets().len(), 1);
    assert_eq!(seats.tickets()[0].seat, "B2");
}

#[test]
fn each_window_reports_its_own_sales_in_order() {
    let plan = the_stalls();
    let results = open_windows(
        &plan,
        vec![
            vec![
                Ticket::new("A1", "Ada"),
                Ticket::new("Z9", "Ada"),
                Ticket::new("A1", "Ada"),
            ],
            vec![Ticket::new("C2", "Cy")],
        ],
    );
    assert_eq!(
        results,
        [
            vec![
                Ok(()),
                Err(SaleError::NoSuchSeat),
                Err(SaleError::AlreadySold)
            ],
            vec![Ok(())],
        ]
    );
}

#[test]
fn the_windows_let_go_of_the_plan_when_they_close() {
    let plan = the_stalls();
    open_windows(&plan, vec![vec![Ticket::new("A1", "Ada")], vec![]]);
    assert_eq!(Arc::strong_count(&plan), 1);
    assert_eq!(plan.lock().unwrap().tickets(), [Ticket::new("A1", "Ada")]);
}
