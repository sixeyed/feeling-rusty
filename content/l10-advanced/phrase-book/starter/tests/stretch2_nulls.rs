//! Null pointers, in a file of their own: a function that reads or writes
//! through one ends this whole test program, rather than failing a test.

use std::ffi::c_char;
use std::ptr;

use l10_phrase_book::ffi::{PB_NULL_POINTER, phrase_book_lookup};

#[test]
fn each_null_pointer_is_refused() {
    let mut out = [0x55 as c_char; 64];
    let (language, key) = (c"en".as_ptr(), c"hello".as_ptr());
    // SAFETY: every pointer is null or valid, which is all the function asks.
    unsafe {
        assert_eq!(
            phrase_book_lookup(ptr::null(), key, out.as_mut_ptr(), out.len()),
            PB_NULL_POINTER,
            "a null language"
        );
        assert_eq!(
            phrase_book_lookup(language, ptr::null(), out.as_mut_ptr(), out.len()),
            PB_NULL_POINTER,
            "a null key"
        );
        assert_eq!(
            phrase_book_lookup(language, key, ptr::null_mut(), 64),
            PB_NULL_POINTER,
            "a null out"
        );
    }
    assert_eq!(out, [0x55 as c_char; 64], "nothing should be written");
}
