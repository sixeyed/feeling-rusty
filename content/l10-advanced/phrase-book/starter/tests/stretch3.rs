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

/// Checks that `text` was handed over still allocated, and reads `expected`.
/// `before` is `live_bytes()` from just before it was handed out. Reads
/// nothing unless the bytes are still there, so a dangling pointer fails
/// here rather than being read.
fn check_handed_over(text: *mut c_char, before: isize, expected: &str) {
    assert!(!text.is_null(), "expected {expected:?}, got null");
    let held = live_bytes() - before;
    assert!(
        held > expected.len() as isize,
        "the string should still be allocated by Rust's allocator (through \
         `CString::into_raw`), {} bytes with its NUL, but only {held} bytes are",
        expected.len() + 1
    );
    // SAFETY: not null, and still allocated, so a string we were handed.
    let read = unsafe { CStr::from_ptr(text) }.to_bytes();
    assert_eq!(read, expected.as_bytes());
}

#[test]
fn translate_hands_out_a_string_the_caller_owns() {
    let before = live_bytes();
    // SAFETY: two C strings.
    let text = unsafe { phrase_book_translate(c"es".as_ptr(), c"station".as_ptr()) };
    check_handed_over(text, before, "¿Dónde está la estación?");
    // SAFETY: handed out by the phrase book, and freed only here.
    unsafe { phrase_book_free_string(text) };
    assert_eq!(live_bytes() - before, 0, "every byte should be freed");
}

#[test]
fn introduce_fills_in_a_name_from_c() {
    let name = FromC::new("Zoë\0".as_bytes());
    let before = live_bytes();
    // SAFETY: two C strings.
    let text = unsafe { phrase_book_introduce(c"fr".as_ptr(), name.as_ptr()) };
    check_handed_over(text, before, "Je m'appelle Zoë");
    // SAFETY: handed out by the phrase book, and freed only here.
    unsafe { phrase_book_free_string(text) };
    assert_eq!(live_bytes() - before, 0, "every byte should be freed");
}

#[test]
fn no_string_means_null_and_nothing_allocated() {
    let latin1 = FromC::new(b"Ren\xe9\0");
    let before = live_bytes();
    // SAFETY: each is null or a C string, and null may be freed.
    unsafe {
        assert!(phrase_book_translate(c"fr".as_ptr(), c"umbrella".as_ptr()).is_null());
        assert!(phrase_book_translate(ptr::null(), c"hello".as_ptr()).is_null());
        assert!(phrase_book_introduce(c"it".as_ptr(), c"Ada".as_ptr()).is_null());
        assert!(phrase_book_introduce(c"fr".as_ptr(), ptr::null()).is_null());
        assert!(phrase_book_introduce(c"fr".as_ptr(), latin1.as_ptr()).is_null());
        phrase_book_free_string(ptr::null_mut());
    }
    assert_eq!(live_bytes() - before, 0, "nothing should be left allocated");
}

#[test]
fn every_string_handed_out_by_name_comes_back() {
    let start = live_bytes();
    let mut handed_out = Vec::with_capacity(3);
    let wanted = [
        (c"hello", "Guten Tag"),
        (c"thank-you", "Danke schön"),
        (c"bill", "Die Rechnung, bitte"),
    ];
    for (key, expected) in wanted {
        let before = live_bytes();
        // SAFETY: the declaration in `firmware` matches the function, and
        // the arguments are C strings.
        let text = unsafe { firmware::phrase_book_translate(c"de".as_ptr(), key.as_ptr()) };
        check_handed_over(text, before, expected);
        handed_out.push(text);
    }
    let before = live_bytes();
    // SAFETY: as above.
    let text = unsafe { firmware::phrase_book_introduce(c"es".as_ptr(), c"Ada".as_ptr()) };
    check_handed_over(text, before, "Me llamo Ada");
    handed_out.push(text);
    for text in handed_out.drain(..) {
        // SAFETY: handed out by the phrase book, and freed only here.
        unsafe { firmware::phrase_book_free_string(text) };
    }
    drop(handed_out);
    assert_eq!(live_bytes() - start, 0, "every byte should be freed");
}
