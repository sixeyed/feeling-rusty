mod common;

use common::within_two_seconds;
use l6_toll_booth::Booth;
use std::sync::Arc;
use std::thread;

#[test]
fn a_new_booth_has_let_no_cars_through() {
    assert_eq!(Booth::new().cars(), 0);
}

#[test]
fn each_car_gets_the_next_receipt_number() {
    let booth = Booth::new();
    assert_eq!(booth.let_through(), 1);
    assert_eq!(booth.let_through(), 2);
    assert_eq!(booth.let_through(), 3);
    assert_eq!(booth.cars(), 3);
}

#[test]
fn reading_the_count_doesnt_change_it() {
    let booth = Booth::new();
    booth.let_through();
    assert_eq!(booth.cars(), 1);
    assert_eq!(booth.cars(), 1);
    assert_eq!(booth.let_through(), 2);
}

#[test]
fn four_lanes_add_up_exactly() {
    let booth = Arc::new(Booth::new());
    let counting = Arc::clone(&booth);
    within_two_seconds("four lanes of 1000 cars each", move || {
        let lanes: Vec<_> = (0..4)
            .map(|_| {
                let booth = Arc::clone(&counting);
                thread::spawn(move || {
                    for _ in 0..1000 {
                        booth.let_through();
                    }
                })
            })
            .collect();
        for lane in lanes {
            lane.join().expect("a lane's thread panicked");
        }
    });
    assert_eq!(booth.cars(), 4000);
}
