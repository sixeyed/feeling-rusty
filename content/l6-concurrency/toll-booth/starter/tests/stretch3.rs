mod common;

use common::within_two_seconds;
use l6_toll_booth::stretch3::{cars_this_lane, close_lane, count_car};
use std::sync::{Arc, Barrier};
use std::thread;

/// Opens one lane for each number in `cars`, each on a thread of its own.
/// Each lane counts its cars, then waits until every lane has counted
/// before it hands back what `finish` says, so all the lanes are open, with
/// their counting done, at the same moment.
fn open_lanes(cars: Vec<u32>, finish: fn() -> u32) -> Vec<u32> {
    within_two_seconds("every lane to count its cars", move || {
        let all_counted = Arc::new(Barrier::new(cars.len()));
        let lanes: Vec<_> = cars
            .into_iter()
            .map(|cars| {
                let all_counted = Arc::clone(&all_counted);
                thread::spawn(move || {
                    for _ in 0..cars {
                        count_car();
                    }
                    all_counted.wait();
                    finish()
                })
            })
            .collect();
        lanes
            .into_iter()
            .map(|lane| lane.join().expect("a lane's thread panicked"))
            .collect()
    })
}

#[test]
fn a_new_lane_has_counted_no_cars() {
    assert_eq!(open_lanes(vec![0], cars_this_lane), [0]);
}

#[test]
fn a_lane_counts_its_own_cars() {
    assert_eq!(open_lanes(vec![3], cars_this_lane), [3]);
}

#[test]
fn lanes_open_at_once_each_see_only_their_own_cars() {
    assert_eq!(
        open_lanes(vec![2, 5, 1], cars_this_lane),
        [2, 5, 1],
        "each lane should see only its own cars"
    );
}

#[test]
fn other_lanes_cars_dont_reach_the_thread_that_opened_them() {
    let (before, after) = within_two_seconds("three lanes to count their cars", || {
        let before = cars_this_lane();
        open_lanes(vec![4, 4, 4], cars_this_lane);
        (before, cars_this_lane())
    });
    assert_eq!(before, 0);
    assert_eq!(
        after, 0,
        "the cars counted on other threads shouldn't show up on this one"
    );
}

#[test]
fn closing_a_lane_hands_back_its_tally_and_starts_again() {
    let (closed, after) = within_two_seconds("a lane to close", || {
        for _ in 0..4 {
            count_car();
        }
        let closed = close_lane();
        count_car();
        (closed, cars_this_lane())
    });
    assert_eq!(closed, 4);
    assert_eq!(
        after, 1,
        "after close_lane the tally should start again from 0"
    );
}

#[test]
fn the_days_total_is_every_lanes_tally_added_up() {
    let closed = open_lanes(vec![3, 0, 6, 1], close_lane);
    assert_eq!(closed, [3, 0, 6, 1]);
    assert_eq!(closed.iter().sum::<u32>(), 10);
}
