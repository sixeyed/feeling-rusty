//! Calls a careless function can't survive. A null it reads through ends
//! the test program with a segmentation fault, and a panic inside an
//! `extern "C"` function aborts it, so check what these show before
//! looking for a failed assertion.

mod common;

use std::ffi::c_char;
use std::ptr;

use common::FromC;
use l10_phrase_book::ffi::{
    PB_NOT_UTF8, PB_NULL_POINTER, PB_TOO_SMALL, PB_UNKNOWN_PHRASE, phrase_book_lookup,
};

/// A byte that isn't NUL, to show what was written over.
const UNTOUCHED: c_char = 0x55;

#[test]
fn each_null_pointer_is_refused() {
    let mut out = [UNTOUCHED; 64];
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
    assert_eq!(out, [UNTOUCHED; 64], "nothing should be written");
}

#[test]
fn an_unknown_phrase_is_reported() {
    let mut out = [UNTOUCHED; 64];
    // SAFETY: two C strings, and a buffer of the length given.
    let code = unsafe {
        phrase_book_lookup(
            c"fr".as_ptr(),
            c"umbrella".as_ptr(),
            out.as_mut_ptr(),
            out.len(),
        )
    };
    assert_eq!(code, PB_UNKNOWN_PHRASE);
    // SAFETY: as above.
    let code = unsafe {
        phrase_book_lookup(
            c"it".as_ptr(),
            c"hello".as_ptr(),
            out.as_mut_ptr(),
            out.len(),
        )
    };
    assert_eq!(code, PB_UNKNOWN_PHRASE);
    assert_eq!(out, [UNTOUCHED; 64], "nothing should be written");
}

#[test]
fn a_key_that_is_not_utf8_is_refused() {
    let key = FromC::new(b"caf\xe9\0");
    let mut out = [UNTOUCHED; 64];
    // SAFETY: as above.
    let code =
        unsafe { phrase_book_lookup(c"fr".as_ptr(), key.as_ptr(), out.as_mut_ptr(), out.len()) };
    assert_eq!(code, PB_NOT_UTF8);
    assert_eq!(out, [UNTOUCHED; 64], "nothing should be written");
}

#[test]
fn a_buffer_one_byte_short_is_refused() {
    // "Danke schön" is 12 bytes, so 12 leaves no room for the NUL.
    let mut out = [UNTOUCHED; 12];
    // SAFETY: as above.
    let code = unsafe {
        phrase_book_lookup(
            c"de".as_ptr(),
            c"thank-you".as_ptr(),
            out.as_mut_ptr(),
            out.len(),
        )
    };
    assert_eq!(code, PB_TOO_SMALL);
    assert_eq!(out, [UNTOUCHED; 12], "nothing should be written");
}

#[test]
fn an_empty_buffer_is_refused() {
    let mut out = [UNTOUCHED; 1];
    // SAFETY: a length of 0 lets the function write nothing at all.
    let code =
        unsafe { phrase_book_lookup(c"en".as_ptr(), c"hello".as_ptr(), out.as_mut_ptr(), 0) };
    assert_eq!(code, PB_TOO_SMALL);
    assert_eq!(out, [UNTOUCHED; 1], "nothing should be written");
}
