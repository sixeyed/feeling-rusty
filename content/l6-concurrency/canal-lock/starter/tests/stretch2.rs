mod common;

use std::thread;

use common::within_two_seconds;
use l6_canal_lock::stretch2::WaterLevel;
use l6_canal_lock::Level::{self, High, Low};

/// Waits until `count` boats are waiting in `wait_for`. It asks `waiting()`
/// again and again, with `thread::yield_now()` between asks to let the other
/// threads run.
fn until_waiting(water: &WaterLevel, count: usize) {
    while water.waiting() < count {
        thread::yield_now();
    }
}

/// Starts `boats` boats, each on a thread of its own, all waiting for the
/// chamber to reach `wanted`. Once every one of them is waiting, the keeper
/// sets the level to `wanted`. Returns the level and the number of boats
/// still waiting, once every boat has gone.
fn boats_wait_then_the_level_changes(from: Level, wanted: Level, boats: usize) -> (Level, usize) {
    within_two_seconds(
        "the waiting boats to go once the level changed",
        "did anything wake them when the water reached their level?",
        move || {
            let water = WaterLevel::new(from);
            thread::scope(|s| {
                for _ in 0..boats {
                    s.spawn(|| water.wait_for(wanted));
                }
                until_waiting(&water, boats);
                water.set(wanted);
            });
            (water.level(), water.waiting())
        },
    )
}

#[test]
fn a_boat_already_at_its_level_goes_straight_through() {
    let (high, low) = within_two_seconds(
        "a boat to go through a chamber already at its level",
        "is the boat waiting for a change that happened before it arrived?",
        || {
            let water = WaterLevel::new(Low);
            water.set(High);
            water.wait_for(High);
            let high = water.waiting();
            let water = WaterLevel::new(Low);
            water.wait_for(Low);
            (high, water.waiting())
        },
    );
    assert_eq!(high, 0, "no boat should still be waiting");
    assert_eq!(low, 0, "no boat should still be waiting");
}

#[test]
fn a_waiting_boat_goes_when_the_chamber_fills() {
    let (level, waiting) = boats_wait_then_the_level_changes(Low, High, 1);
    assert_eq!(level, High);
    assert_eq!(waiting, 0, "no boat should still be waiting");
}

#[test]
fn a_waiting_boat_goes_when_the_chamber_empties() {
    let (level, waiting) = boats_wait_then_the_level_changes(High, Low, 1);
    assert_eq!(level, Low);
    assert_eq!(waiting, 0, "no boat should still be waiting");
}

#[test]
fn every_boat_waiting_for_the_level_goes() {
    let (level, waiting) = boats_wait_then_the_level_changes(Low, High, 3);
    assert_eq!(level, High);
    assert_eq!(waiting, 0, "no boat should still be waiting");
}
