//! A coat that counts its own drops, so a test can see a coat dropped twice
//! or never, with nothing on the heap that a second drop could free again.

use std::cell::Cell;

thread_local! {
    static DROPPED: Cell<usize> = const { Cell::new(0) };
}

/// A coat with a name on its ticket. Dropping one adds 1 to this thread's
/// count of dropped coats.
#[derive(Debug, PartialEq, Eq)]
pub struct Tally(pub &'static str);

impl Drop for Tally {
    fn drop(&mut self) {
        DROPPED.with(|dropped| dropped.set(dropped.get() + 1));
    }
}

/// How many coats `work` drops, counted on this thread only.
pub fn drops_in(work: impl FnOnce()) -> usize {
    let before = DROPPED.with(Cell::get);
    work();
    DROPPED.with(Cell::get) - before
}
