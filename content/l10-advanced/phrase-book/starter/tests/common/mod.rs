//! A string that C owns: the tests' stand-in for text from the firmware.

use std::ffi::{c_char, c_void};

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(memory: *mut c_void);
}

/// Bytes in memory from C's `malloc`, freed with C's `free` when dropped.
pub struct FromC {
    memory: *mut c_char,
}

impl FromC {
    /// Copies `bytes` into memory from `malloc`. They should end with a NUL.
    pub fn new(bytes: &[u8]) -> FromC {
        // SAFETY: malloc can be called with any size.
        let memory = unsafe { malloc(bytes.len().max(1)) }.cast::<c_char>();
        assert!(!memory.is_null(), "malloc ran out of memory");
        // SAFETY: `memory` has room for `bytes.len()` bytes, and is new, so
        // it doesn't overlap `bytes`.
        unsafe { memory.copy_from_nonoverlapping(bytes.as_ptr().cast::<c_char>(), bytes.len()) };
        FromC { memory }
    }

    /// The pointer C would pass.
    pub fn as_ptr(&self) -> *const c_char {
        self.memory
    }
}

impl Drop for FromC {
    fn drop(&mut self) {
        // SAFETY: `memory` came from malloc and is freed only here.
        unsafe { free(self.memory.cast::<c_void>()) };
    }
}
