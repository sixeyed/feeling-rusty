//! What the lab needs once a batch is developed: the ink to charge each
//! order for, and the order the prints are packed in.

use crate::Print;
use rayon::prelude::*;
use std::collections::HashMap;

/// How much ink each order's prints took, by order number.
///
/// Each of rayon's pieces of the batch adds into a map of its own, and the
/// maps are merged at the end, so no thread waits for another.
pub fn ink_by_order(prints: &[Print]) -> HashMap<u32, u64> {
    prints
        .par_iter()
        .fold(HashMap::new, |mut totals, print| {
            *totals.entry(print.order).or_insert(0) += print.ink();
            totals
        })
        .reduce(HashMap::new, merge)
}

/// Adds the totals in `other` to those in `totals`.
fn merge(mut totals: HashMap<u32, u64>, other: HashMap<u32, u64>) -> HashMap<u32, u64> {
    for (order, ink) in other {
        *totals.entry(order).or_insert(0) += ink;
    }
    totals
}

/// Puts the prints in packing order: by order number, and within an order,
/// in the order they were in before.
pub fn packing_list(prints: &mut [Print]) {
    prints.par_sort_by_key(|print| print.order);
}
