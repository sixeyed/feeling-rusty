//! A global allocator that hands every request to the system allocator and
//! keeps count, for each thread, of how many bytes are allocated and not yet
//! freed. Tests on other threads can't change this thread's count.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static LIVE_BYTES: Cell<isize> = const { Cell::new(0) };
}

struct Counting;

fn count(change: isize) {
    // `try_with` because a thread's allocations go on after its locals are gone.
    let _ = LIVE_BYTES.try_with(|live| live.set(live.get() + change));
}

// SAFETY: every call goes straight to `System`, which meets `GlobalAlloc`'s
// rules; the counting around it never allocates and never panics.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller keeps `alloc`'s promises, and we pass them on.
        let block = unsafe { System.alloc(layout) };
        if !block.is_null() {
            count(layout.size() as isize);
        }
        block
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        count(-(layout.size() as isize));
        // SAFETY: `block` came from `alloc` above, which got it from `System`.
        unsafe { System.dealloc(block, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// How many more bytes are allocated on this thread after `work` than
/// before it: 0 when everything `work` allocated was freed again.
pub fn bytes_left_by(work: impl FnOnce()) -> isize {
    let before = LIVE_BYTES.with(Cell::get);
    work();
    LIVE_BYTES.with(Cell::get) - before
}
