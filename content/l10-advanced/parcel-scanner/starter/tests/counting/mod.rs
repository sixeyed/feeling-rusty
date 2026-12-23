//! An allocator that counts. It hands every request to the system's own
//! allocator, and adds one to a count for each allocation or reallocation
//! made on the current thread.
//!
//! The count is kept per thread, because the tests in a file run side by
//! side on threads of one process, and a count shared by all of them would
//! pick up the other tests' allocations. So it can't see allocations made
//! on any thread but the test's own, and anything printed inside the
//! measured code would be counted too.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;

thread_local! {
    // A `const` initialiser means the count needs no allocation of its own
    // to set up, so counting can't call the allocator it's counting for.
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

/// Install with `#[global_allocator] static COUNTER: Counting = Counting;`.
pub struct Counting;

fn count_one() {
    // `try_with` because a thread that's shutting down may free memory
    // after its count has gone; those frees aren't counted anyway.
    let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
}

// SAFETY: every method defined here passes its arguments straight to
// `System`, which meets `GlobalAlloc`'s contract, and returns what `System`
// returned; `alloc_zeroed`'s default calls `alloc`.
// Counting touches only a thread-local `Cell`, never the memory handed out,
// and can't panic, so nothing unwinds out of the allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count_one();
        // SAFETY: the caller keeps `alloc`'s contract (a non-zero size),
        // which is the same contract `System.alloc` has.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` came from this allocator with `layout`, so from
        // `System` with `layout`, as `System.dealloc` requires.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count_one();
        // SAFETY: the caller keeps `realloc`'s contract, and `ptr` came
        // from `System`, as above.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

/// How many allocations `work` makes on this thread. What it returns is
/// passed through `black_box`, so the compiler can't see that it's unused
/// and leave out the allocations that made it.
pub fn allocations_in<R>(work: impl FnOnce() -> R) -> usize {
    let before = ALLOCATIONS.with(Cell::get);
    let result = black_box(work());
    let after = ALLOCATIONS.with(Cell::get);
    drop(result);
    after - before
}
