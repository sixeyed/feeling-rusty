mod common;

use std::cell::Cell;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use common::within_two_seconds;
use l6_box_office::stretch1::sell_best_available;
use l6_box_office::{SaleError, SeatingPlan, Ticket};

fn nothing() {}

type Sale = Result<String, SaleError>;

/// What happened when Ada and Bo both asked for the best seat.
struct TwoWindows {
    ada: Sale,
    bo: Sale,
    tickets: Vec<Ticket>,
}

/// Ada asks for the best seat at one window, on a thread of its own. When
/// her sale calls `between`, Bo asks for the best seat at a second window, on
/// another thread. If Ada's window isn't holding the plan's lock at that
/// moment, Bo's whole sale happens there and then, before Ada's ticket is
/// issued; if it is holding it, Bo waits for the lock like anyone else.
fn ada_then_bo(seats: &[&str]) -> TwoWindows {
    let plan = Arc::new(Mutex::new(SeatingPlan::new(seats)));
    let (bo_sender, bo_receiver) = mpsc::channel();
    let ada_plan = Arc::clone(&plan);
    let (ada, between_called) = within_two_seconds("Ada's sale", move || {
        let bo_sender = Cell::new(Some(bo_sender));
        let between_called = Cell::new(false);
        let ada = sell_best_available(&ada_plan, "Ada", || {
            between_called.set(true);
            // Bo goes to the second window only the first time.
            if let Some(bo_sender) = bo_sender.take() {
                // try_lock takes the lock only if nobody holds it, and never waits.
                let gap = match ada_plan.try_lock() {
                    Ok(seats) => {
                        assert!(
                            seats.tickets().is_empty(),
                            "between should be called before the ticket is issued"
                        );
                        true
                    }
                    Err(_) => false,
                };
                let bo_plan = Arc::clone(&ada_plan);
                let bo = thread::spawn(move || {
                    let _ = bo_sender.send(sell_best_available(&bo_plan, "Bo", nothing));
                });
                if gap {
                    // Ada's window let go of the plan: Bo buys in the gap.
                    let _ = bo.join();
                }
            }
        });
        (ada, between_called.get())
    });
    assert!(
        between_called,
        "sell_best_available should call between once the seat is found"
    );
    let bo = match bo_receiver.recv_timeout(Duration::from_secs(2)) {
        Ok(bo) => bo,
        Err(RecvTimeoutError::Timeout) => {
            panic!("still waiting after 2 seconds for Bo's sale: is something deadlocked?")
        }
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the thread running Bo's sale panicked before answering")
        }
    };
    let tickets = plan.lock().unwrap().tickets().to_vec();
    TwoWindows { ada, bo, tickets }
}

#[test]
fn best_available_sells_seats_in_plan_order() {
    let (sales, tickets) = within_two_seconds("three sales at one window", || {
        let plan = Mutex::new(SeatingPlan::new(&["A1", "A2"]));
        let sales = vec![
            sell_best_available(&plan, "Ada", nothing),
            sell_best_available(&plan, "Bo", nothing),
            sell_best_available(&plan, "Cy", nothing),
        ];
        let tickets = plan.lock().unwrap().tickets().to_vec();
        (sales, tickets)
    });
    assert_eq!(
        sales,
        [
            Ok("A1".to_string()),
            Ok("A2".to_string()),
            Err(SaleError::SoldOut)
        ]
    );
    assert_eq!(tickets, [Ticket::new("A1", "Ada"), Ticket::new("A2", "Bo")]);
}

#[test]
fn two_windows_never_sell_the_same_seat() {
    let windows = ada_then_bo(&["A1", "A2", "A3"]);
    assert_ne!(
        windows.ada, windows.bo,
        "Ada and Bo were both sold the same seat"
    );
    assert_eq!(windows.tickets.len(), 2);
    assert_ne!(
        windows.tickets[0].seat, windows.tickets[1].seat,
        "two tickets were issued for one seat"
    );
}

#[test]
fn the_window_that_asked_first_gets_the_best_seat() {
    let windows = ada_then_bo(&["A1", "A2", "A3"]);
    assert_eq!(windows.ada, Ok("A1".to_string()), "Ada asked first");
    assert_eq!(windows.bo, Ok("A2".to_string()));
    assert_eq!(
        windows.tickets,
        [Ticket::new("A1", "Ada"), Ticket::new("A2", "Bo")]
    );
}

#[test]
fn the_last_seat_is_sold_once() {
    let windows = ada_then_bo(&["A1"]);
    assert_eq!(windows.ada, Ok("A1".to_string()), "Ada asked first");
    assert_eq!(
        windows.bo,
        Err(SaleError::SoldOut),
        "Bo should hear the show is sold out"
    );
    assert_eq!(windows.tickets, [Ticket::new("A1", "Ada")]);
}
