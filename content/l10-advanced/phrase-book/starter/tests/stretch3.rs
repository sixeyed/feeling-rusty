mod common;
mod counting;

use std::ffi::{CStr, c_char};
use std::ptr;

use common::FromC;
use counting::{Counting, live_bytes};
use l10_phrase_book::ffi::{phrase_book_free_string, phrase_book_introduce, phrase_book_translate};

#[global_allocator]
static COUNTING: Counting = Counting;

/// How the translator's C header declares them.
mod firmware {
    use std::ffi::c_char;

    unsafe extern "C" {
        pub fn phrase_book_translate(language: *const c_char, key: *const c_char) -> *mut c_char;
        pub fn phrase_book_introduce(language: *const c_char, name: *const c_char) -> *mut c_char;
        pub fn phrase_book_free_string(text: *mut c_char);
    }
}

/// Checks that `text` is a string the caller now owns, still allocated,
/// reading `expected`, and gives it back with `phrase_book_free_string`.
/// `before` is `live_bytes()` from before it was handed out.
fn read_and_free(text: *mut c_char, before: isize, expected: &str) {
    assert!(!text.is_null(), "expected {expected:?}, got null");
    let held = live_bytes() - before;
    assert!(
        held > expected.len() as isize,
        "the string was handed out, so it should still be allocated, \
         {} bytes with its NUL, but only {held} bytes are",
        expected.len() + 1
    );
    // SAFETY: not null, and still allocated, so a string we were handed.
    let read = unsafe { CStr::from_ptr(text) }.to_bytes();
    assert_eq!(read, expected.as_bytes());
    // SAFETY: handed out by the phrase book, and freed only here.
    unsafe { phrase_book_free_string(text) };
}

#[test]
fn translate_hands_out_a_string_the_caller_owns() {
    let before = live_bytes();
    // SAFETY: two C strings.
    let text = unsafe { phrase_book_translate(c"es".as_ptr(), c"station".as_ptr()) };
    read_and_free(text, before, "¿Dónde está la estación?");
    assert_eq!(live_bytes() - before, 0, "every byte should be freed");
}

#[test]
fn introduce_fills_in_a_name_from_c() {
    let name = FromC::new("Zoë\0".as_bytes());
    let before = live_bytes();
    // SAFETY: two C strings.
    let text = unsafe { phrase_book_introduce(c"fr".as_ptr(), name.as_ptr()) };
    read_and_free(text, before, "Je m'appelle Zoë");
    assert_eq!(live_bytes() - before, 0, "every byte should be freed");
}

#[test]
fn every_string_handed_out_comes_back() {
    let before = live_bytes();
    let mut handed_out = Vec::new();
    for key in [c"hello", c"thank-you", c"bill"] {
        // SAFETY: two C strings.
        handed_out.push(unsafe { phrase_book_translate(c"de".as_ptr(), key.as_ptr()) });
    }
    let expected = ["Guten Tag", "Danke schön", "Die Rechnung, bitte"];
    for (text, expected) in handed_out.iter().zip(expected) {
        assert!(!text.is_null(), "expected {expected:?}, got null");
        // SAFETY: not null, so a string we were handed.
        assert_eq!(
            unsafe { CStr::from_ptr(*text) }.to_bytes(),
            expected.as_bytes()
        );
    }
    for text in handed_out.drain(..) {
        // SAFETY: handed out by the phrase book, and freed only here.
        unsafe { phrase_book_free_string(text) };
    }
    drop(handed_out);
    assert_eq!(live_bytes() - before, 0, "every byte should be freed");
}

#[test]
fn no_string_means_null_and_nothing_allocated() {
    let latin1 = FromC::new(b"Ren\xe9\0");
    let before = live_bytes();
    // SAFETY: each is null or a C string.
    unsafe {
        assert!(phrase_book_translate(c"fr".as_ptr(), c"umbrella".as_ptr()).is_null());
        assert!(phrase_book_translate(ptr::null(), c"hello".as_ptr()).is_null());
        assert!(phrase_book_introduce(c"it".as_ptr(), c"Ada".as_ptr()).is_null());
        assert!(phrase_book_introduce(c"fr".as_ptr(), ptr::null()).is_null());
        assert!(phrase_book_introduce(c"fr".as_ptr(), latin1.as_ptr()).is_null());
    }
    assert_eq!(live_bytes() - before, 0, "nothing should be left allocated");
}

#[test]
fn freeing_null_does_nothing() {
    // SAFETY: null is allowed.
    unsafe { phrase_book_free_string(ptr::null_mut()) };
}

#[test]
fn all_three_are_exported_under_their_own_names() {
    let before = live_bytes();
    // SAFETY: the declarations in `firmware` match the functions, and the
    // arguments are C strings.
    unsafe {
        let text = firmware::phrase_book_translate(c"en".as_ptr(), c"bill".as_ptr());
        assert!(!text.is_null(), "expected \"The bill, please\", got null");
        assert_eq!(CStr::from_ptr(text).to_bytes(), b"The bill, please");
        firmware::phrase_book_free_string(text);
        let text = firmware::phrase_book_introduce(c"es".as_ptr(), c"Ada".as_ptr());
        assert!(!text.is_null(), "expected \"Me llamo Ada\", got null");
        assert_eq!(CStr::from_ptr(text).to_bytes(), b"Me llamo Ada");
        firmware::phrase_book_free_string(text);
    }
    assert_eq!(live_bytes() - before, 0, "every byte should be freed");
}
