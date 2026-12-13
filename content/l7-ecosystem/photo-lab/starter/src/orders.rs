//! What the lab needs once a batch is developed: the ink to charge each
//! order for.

use crate::Print;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;

/// How much ink each order's prints took, by order number.
///
/// The prints are shared out between a pool of workers, as `develop_all`
/// shares out photos, and every worker adds what it finds to one map.
pub fn ink_by_order(prints: &[Print]) -> HashMap<u32, u64> {
    let cores = thread::available_parallelism().map_or(1, |n| n.get());
    let workers = cores.min(prints.len());
    let next = AtomicUsize::new(0);
    let totals = Mutex::new(HashMap::new());

    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::SeqCst);
                let Some(print) = prints.get(index) else {
                    break;
                };
                let ink = print.ink();
                let mut totals = totals.lock().expect("a worker panicked holding the totals");
                *totals.entry(print.order).or_insert(0) += ink;
            });
        }
    });

    totals
        .into_inner()
        .expect("a worker panicked holding the totals")
}
