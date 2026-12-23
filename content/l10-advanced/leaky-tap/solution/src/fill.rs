//! Filling a fixed-size array from the meter's stream of readings, one slot
//! at a time.

use std::mem::MaybeUninit;
use std::ptr;

use crate::day::{Day, HOURS};

/// Takes the first `N` items from `items` into an array, in order.
///
/// Returns `None` if `items` runs out first, and the items already taken are
/// dropped. Items after the first `N` are left in the iterator.
pub fn fill<T, const N: usize>(items: impl IntoIterator<Item = T>) -> Option<[T; N]> {
    let mut items = items.into_iter();
    let mut array = MaybeUninit::<[T; N]>::uninit();
    let first = array.as_mut_ptr().cast::<T>();
    for filled in 0..N {
        let Some(item) = items.next() else {
            // SAFETY: slots `0..filled` were written on earlier rounds and
            // nothing else owns them, so this is the one time they're dropped.
            // The slots after them were never written, and aren't touched.
            unsafe { ptr::drop_in_place(ptr::slice_from_raw_parts_mut(first, filled)) };
            return None;
        };
        // SAFETY: `filled < N`, so the slot is inside the array, and it hasn't
        // been written yet, so nothing is overwritten without being dropped.
        unsafe { first.add(filled).write(item) };
    }
    // SAFETY: the loop wrote every one of the `N` slots.
    Some(unsafe { array.assume_init() })
}

/// A day from the meter's stream of hourly readings, or `None` if the stream
/// ends before all 24 have come.
pub fn day_from(readings: impl IntoIterator<Item = u32>) -> Option<Day> {
    fill::<u32, HOURS>(readings).map(Day::new)
}
