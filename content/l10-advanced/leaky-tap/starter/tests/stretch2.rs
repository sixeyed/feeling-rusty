use std::sync::{Barrier, Mutex, MutexGuard, PoisonError};
use std::thread;

use l10_leaky_tap::usage::{Tariff, record, tariff, total};

/// The running total is one for the whole test binary, and the tests in this
/// file run side by side on threads of their own. Each takes this lock first,
/// so no test sees another's litres.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn one_at_a_time() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn recording_adds_to_the_total() {
    let _turn = one_at_a_time();
    let before = total();
    record(250);
    record(40);
    assert_eq!(total() - before, 290);
}

#[test]
fn meters_on_eight_threads_lose_nothing() {
    let _turn = one_at_a_time();
    let before = total();
    // Every thread waits here until all eight are ready, so they all record
    // at the same time rather than one after another.
    let start = Barrier::new(8);
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                start.wait();
                for _ in 0..100_000 {
                    record(1);
                }
            });
        }
    });
    assert_eq!(total() - before, 800_000);
}

#[test]
fn the_tariff_is_the_price_list() {
    assert_eq!(
        *tariff(),
        Tariff {
            pence_per_cubic_metre: 213,
            standing_charge_pence: 31,
        }
    );
}

#[test]
fn every_thread_gets_the_same_tariff() {
    let here: *const Tariff = tariff();
    let elsewhere: Vec<usize> = thread::scope(|s| {
        let threads: Vec<_> = (0..8)
            .map(|_| s.spawn(|| tariff() as *const Tariff as usize))
            .collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    });
    assert!(
        elsewhere.iter().all(|&address| address == here as usize),
        "the price list should be loaded once and shared, not loaded again"
    );
}
