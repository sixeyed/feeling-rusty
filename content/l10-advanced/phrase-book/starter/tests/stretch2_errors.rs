//! Calls that each need an error code. A panic inside an `extern "C"`
//! function aborts this whole test program, so if this file's row shows a
//! crash rather than a failed assertion, look for the panic.

mod common;

use std::ffi::c_char;

use common::FromC;
use l10_phrase_book::ffi::{PB_NOT_UTF8, PB_TOO_SMALL, PB_UNKNOWN_PHRASE, phrase_book_lookup};

/// A byte that isn't NUL, to show what was written over.
const UNTOUCHED: c_char = 0x55;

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
    assert_eq!(code, PB_UNKNOWN_PHRASE, "an unknown key");
    // SAFETY: as above.
    let code = unsafe {
        phrase_book_lookup(
            c"it".as_ptr(),
            c"hello".as_ptr(),
            out.as_mut_ptr(),
            out.len(),
        )
    };
    assert_eq!(code, PB_UNKNOWN_PHRASE, "an unknown language");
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
fn a_buffer_too_small_is_refused() {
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
    assert_eq!(code, PB_TOO_SMALL, "a buffer one byte short");
    // SAFETY: a length of 0 lets the function write nothing at all.
    let code =
        unsafe { phrase_book_lookup(c"en".as_ptr(), c"hello".as_ptr(), out.as_mut_ptr(), 0) };
    assert_eq!(code, PB_TOO_SMALL, "a buffer of length 0");
    assert_eq!(out, [UNTOUCHED; 12], "nothing should be written");
}
