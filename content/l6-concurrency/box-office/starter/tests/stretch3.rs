mod common;

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use common::within_two_seconds;
use l6_box_office::stretch3::BoxOffice;
use l6_box_office::{SaleError, SeatingPlan, Ticket};

fn the_circle() -> BoxOffice {
    BoxOffice::new(SeatingPlan::new(&["D1", "D2", "D3", "E1", "E2", "E3"]))
}

/// Starts a window that looks at the plan through `with_plan` and, while it
/// is still looking, tells the other window it's in and waits up to a second
/// and a half to hear the same back. It answers with where in memory the plan
/// it saw is, as a number, or with what went wrong.
fn reader(
    office: &Arc<BoxOffice>,
    name: &'static str,
    tell_other: Sender<()>,
    hear_other: Receiver<()>,
) -> thread::JoinHandle<Result<usize, String>> {
    let office = Arc::clone(office);
    thread::spawn(move || {
        office.with_plan(|plan| {
            let _ = tell_other.send(());
            match hear_other.recv_timeout(Duration::from_millis(1500)) {
                Ok(()) => Ok(plan as *const SeatingPlan as usize),
                Err(RecvTimeoutError::Timeout) => Err(format!(
                    "{name} looked at the plan for a second and a half and the other window never got in"
                )),
                Err(RecvTimeoutError::Disconnected) => Err(format!(
                    "the other window panicked while {name} waited for it"
                )),
            }
        })
    })
}

/// Two windows look at the plan at once, each waiting while it looks until
/// the other is looking too. Returns the address each one saw. The whole
/// thing gives up after two seconds.
fn two_readers_meet(office: BoxOffice) -> (usize, usize) {
    let outcome = within_two_seconds("two windows looking at the plan", move || {
        let office = Arc::new(office);
        let (first_in, first_heard) = mpsc::channel();
        let (second_in, second_heard) = mpsc::channel();
        let first = reader(&office, "the first window", first_in, second_heard);
        let second = reader(&office, "the second window", second_in, first_heard);
        (first.join(), second.join())
    });
    match outcome {
        (Ok(Ok(first)), Ok(Ok(second))) => (first, second),
        (Ok(Err(waited)), _) | (_, Ok(Err(waited))) => panic!("{waited}"),
        _ => panic!("a window's thread panicked while it looked at the plan"),
    }
}

/// Runs `work` on the box office, on a thread of its own, and gives up after
/// two seconds.
fn at_the_office<T: Send + 'static>(work: impl FnOnce(&BoxOffice) -> T + Send + 'static) -> T {
    within_two_seconds("the box office", move || work(&the_circle()))
}

#[test]
fn two_windows_can_look_at_the_plan_at_once() {
    two_readers_meet(the_circle());
}

#[test]
fn windows_looking_at_once_see_the_one_plan_not_copies() {
    let office = within_two_seconds("a sale", || {
        let office = the_circle();
        office.sell(Ticket::new("D1", "Ada")).unwrap();
        office
    });
    let (first, second) = two_readers_meet(office);
    assert_eq!(first, second, "each window looked at a copy of the plan");
}

#[test]
fn a_sale_is_seen_by_the_next_window_to_look() {
    let (before, sold, after, left, tickets) = at_the_office(|office| {
        let before = office.is_free("D2");
        let sold = office.sell(Ticket::new("D2", "Ada"));
        let after = office.is_free("D2");
        let tickets = office.with_plan(|plan| plan.tickets().to_vec());
        (before, sold, after, office.seats_left(), tickets)
    });
    assert!(before, "D2 should be free before it's sold");
    assert_eq!(sold, Ok(()));
    assert!(!after, "D2 should not be free after it's sold");
    assert_eq!(left, 5);
    assert_eq!(tickets, [Ticket::new("D2", "Ada")]);
}

#[test]
fn a_seat_is_never_sold_twice() {
    let sales = at_the_office(|office| {
        [
            office.sell(Ticket::new("E3", "Ada")),
            office.sell(Ticket::new("E3", "Bo")),
            office.sell(Ticket::new("Z9", "Bo")),
        ]
    });
    assert_eq!(
        sales,
        [
            Ok(()),
            Err(SaleError::AlreadySold),
            Err(SaleError::NoSuchSeat)
        ]
    );
}

#[test]
fn windows_on_their_own_threads_sell_every_seat_once() {
    let (left, tickets) = within_two_seconds("two windows selling", || {
        let office = Arc::new(the_circle());
        let handles: Vec<_> = [["D1", "D2", "D3"], ["E1", "E2", "E3"]]
            .into_iter()
            .map(|seats| {
                let office = Arc::clone(&office);
                thread::spawn(move || {
                    for seat in seats {
                        office.sell(Ticket::new(seat, "Ada")).unwrap();
                    }
                })
            })
            .collect();
        for handle in handles {
            handle.join().expect("a window's thread panicked");
        }
        (
            office.seats_left(),
            office.with_plan(|plan| plan.tickets().len()),
        )
    });
    assert_eq!(left, 0);
    assert_eq!(tickets, 6);
}
