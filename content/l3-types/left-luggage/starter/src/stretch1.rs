//! The stock-take: questions about a whole row of lockers.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch1;`.

use crate::Locker;

/// The number of the first locker holding something equal to `wanted`, or
/// `None` if no locker does.
pub fn find<T>(lockers: &[Locker<T>], wanted: &T) -> Option<u32> {
    for locker in lockers {
        let item = match locker.peek() {
            Some(item) => item,
            None => continue,
        };
        if item == wanted {
            return Some(locker.number());
        }
    }
    None
}

/// The largest item in the row (the first one, if several are equally
/// large), or `None` if every locker is empty.
pub fn largest<T>(lockers: &[Locker<T>]) -> Option<&T> {
    let mut largest: Option<&T> = None;
    for locker in lockers {
        let item = match locker.peek() {
            Some(item) => item,
            None => continue,
        };
        let bigger = match largest {
            Some(best) => item > best,
            None => true,
        };
        if bigger {
            largest = Some(item);
        }
    }
    largest
}

/// A copy of every stored item, in locker order. The lockers keep their
/// contents.
pub fn stock_take<T>(lockers: &[Locker<T>]) -> Vec<T> {
    let mut list = Vec::new();
    for locker in lockers {
        let item = match locker.peek() {
            Some(item) => item,
            None => continue,
        };
        let copy: T = item.clone();
        list.push(copy);
    }
    list
}
