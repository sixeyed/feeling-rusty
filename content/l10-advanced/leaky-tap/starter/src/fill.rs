//! Filling a fixed-size array from the meter's stream of readings, one slot
//! at a time.

use std::mem::{self, MaybeUninit};
use std::ptr;

use crate::day::{Day, HOURS};

/// Takes the first `N` items from `items` into an array, in order.
///
/// Returns `None` if `items` runs out first, and the items already taken are
/// dropped. Items after the first `N` are left in the iterator.
pub fn fill<T, const N: usize>(items: impl IntoIterator<Item = T>) -> Option<[T; N]> {
    let mut items = items.into_iter();
    // SAFETY: every slot is written in the loop below before the array is
    // read, so it's never used uninitialised.
    let mut array: [T; N] = unsafe { MaybeUninit::uninit().assume_init() };
    for slot in array.iter_mut() {
        match items.next() {
            // SAFETY: `slot` is a place for a `T` inside the array, and
            // `write` doesn't drop the garbage that's there now.
            Some(item) => unsafe { ptr::write(slot, item) },
            None => {
                // Some slots are still garbage, so the array mustn't be
                // dropped.
                mem::forget(array);
                return None;
            }
        }
    }
    Some(array)
}

/// A day from the meter's stream of hourly readings, or `None` if the stream
/// ends before all 24 have come.
pub fn day_from(readings: impl IntoIterator<Item = u32>) -> Option<Day> {
    fill::<u32, HOURS>(readings).map(Day::new)
}
