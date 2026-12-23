//! The strings handed out and given back, for Miri, with the default
//! allocator. Miri reports a string never given back as a leak, and one
//! freed twice, or freed by the wrong allocator, as undefined behaviour.

use std::ffi::CStr;

use l10_phrase_book::ffi::{phrase_book_free_string, phrase_book_introduce, phrase_book_translate};

#[test]
fn a_translation_goes_back_to_the_phrase_book() {
    // SAFETY: two C strings.
    let text = unsafe { phrase_book_translate(c"fr".as_ptr(), c"bill".as_ptr()) };
    assert!(!text.is_null(), "expected a phrase, got null");
    // SAFETY: not null, so a string we were handed.
    assert_eq!(
        unsafe { CStr::from_ptr(text) }.to_bytes(),
        "L'addition, s'il vous plaît".as_bytes()
    );
    // SAFETY: handed out by the phrase book, and freed only here.
    unsafe { phrase_book_free_string(text) };
}

#[test]
fn an_introduction_goes_back_to_the_phrase_book() {
    // SAFETY: two C strings.
    let text = unsafe { phrase_book_introduce(c"de".as_ptr(), c"Ada".as_ptr()) };
    assert!(!text.is_null(), "expected a phrase, got null");
    // SAFETY: not null, so a string we were handed.
    assert_eq!(
        unsafe { CStr::from_ptr(text) }.to_bytes(),
        "Ich heiße Ada".as_bytes()
    );
    // SAFETY: handed out by the phrase book, and freed only here.
    unsafe { phrase_book_free_string(text) };
}

#[test]
fn null_goes_back_too() {
    // SAFETY: null is allowed.
    unsafe { phrase_book_free_string(std::ptr::null_mut()) };
}
