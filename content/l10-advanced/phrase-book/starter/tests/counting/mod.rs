//! An allocator that counts, for each thread, the bytes allocated and not
//! yet freed. Tests on other threads can't disturb the count.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static LIVE: Cell<isize> = const { Cell::new(0) };
}

fn count(bytes: isize) {
    // Ignored while the thread is being torn down, when the count is gone.
    let _ = LIVE.try_with(|live| live.set(live.get() + bytes));
}

/// Passes everything to the system allocator, and counts it.
pub struct Counting;

// SAFETY: every call goes to `System` unchanged; counting only adds to a
// thread-local number, which never allocates.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's promises about `layout` are passed on.
        let memory = unsafe { System.alloc(layout) };
        if !memory.is_null() {
            count(layout.size() as isize);
        }
        memory
    }

    unsafe fn dealloc(&self, memory: *mut u8, layout: Layout) {
        count(-(layout.size() as isize));
        // SAFETY: as above.
        unsafe { System.dealloc(memory, layout) };
    }

    unsafe fn realloc(&self, memory: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: as above.
        let moved = unsafe { System.realloc(memory, layout, new_size) };
        if !moved.is_null() {
            count(new_size as isize - layout.size() as isize);
        }
        moved
    }
}

/// Bytes this thread has allocated and not yet freed.
pub fn live_bytes() -> isize {
    LIVE.with(Cell::get)
}
