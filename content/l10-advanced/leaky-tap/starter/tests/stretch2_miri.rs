//! The stage's Miri check runs this file. It calls `record` and `total` inside
//! `unsafe` blocks, so it builds both while they're still `unsafe fn`s and
//! once they're safe, and Miri can watch two threads share the total.

#![allow(unused_unsafe)]

use std::thread;

use l10_leaky_tap::usage::{record, total};

#[test]
fn two_meters_record_at_once() {
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                for _ in 0..3 {
                    // SAFETY: none, while `record` is an `unsafe fn`: this
                    // breaks its rule on purpose so that Miri sees the race.
                    // Once `record` is safe, the block does nothing.
                    unsafe { record(1) }
                }
            });
        }
    });
    // SAFETY: both threads have finished, so nothing else is in the module.
    assert_eq!(unsafe { total() }, 6);
}
