use std::ffi::{CStr, c_char, c_int};

use l10_phrase_book::ffi::{
    PB_NOT_UTF8, PB_NULL_POINTER, PB_OK, PB_TOO_SMALL, PB_UNKNOWN_PHRASE, phrase_book_lookup,
};

/// How the translator's C header declares it. Calling through this finds the
/// function by its symbol name, as C would.
mod firmware {
    use std::ffi::{c_char, c_int};

    unsafe extern "C" {
        pub fn phrase_book_lookup(
            language: *const c_char,
            key: *const c_char,
            out: *mut c_char,
            out_len: usize,
        ) -> c_int;
    }
}

#[test]
fn codes_match_the_c_header() {
    assert_eq!(
        [
            PB_OK,
            PB_NULL_POINTER,
            PB_NOT_UTF8,
            PB_UNKNOWN_PHRASE,
            PB_TOO_SMALL
        ],
        [0, -1, -2, -3, -4]
    );
}

#[test]
fn lookup_is_a_c_function() {
    let lookup: unsafe extern "C" fn(*const c_char, *const c_char, *mut c_char, usize) -> c_int =
        phrase_book_lookup;
    let mut out = [0 as c_char; 64];
    // SAFETY: two C strings, and a buffer of the length given.
    let code = unsafe {
        lookup(
            c"en".as_ptr(),
            c"hello".as_ptr(),
            out.as_mut_ptr(),
            out.len(),
        )
    };
    assert_eq!(code, PB_OK);
}

#[test]
fn lookup_copies_the_phrase_and_its_nul() {
    let mut out = [0x55 as c_char; 64];
    // SAFETY: as above.
    let code = unsafe {
        phrase_book_lookup(
            c"fr".as_ptr(),
            c"station".as_ptr(),
            out.as_mut_ptr(),
            out.len(),
        )
    };
    assert_eq!(code, PB_OK);
    assert!(out.contains(&0), "the phrase should end with a NUL");
    // SAFETY: there's a NUL in the buffer.
    let text = unsafe { CStr::from_ptr(out.as_ptr()) };
    assert_eq!(text.to_bytes(), "Où est la gare ?".as_bytes());
}

#[test]
fn lookup_fits_a_buffer_of_exactly_the_right_size() {
    // "Danke schön" is 12 bytes, and the NUL makes 13.
    let mut out = [0x55 as c_char; 13];
    // SAFETY: as above.
    let code = unsafe {
        phrase_book_lookup(
            c"de".as_ptr(),
            c"thank-you".as_ptr(),
            out.as_mut_ptr(),
            out.len(),
        )
    };
    assert_eq!(code, PB_OK);
    assert_eq!(out[12], 0, "the last byte should be the NUL");
    // SAFETY: the last byte is a NUL.
    let text = unsafe { CStr::from_ptr(out.as_ptr()) };
    assert_eq!(text.to_bytes(), "Danke schön".as_bytes());
}

#[test]
fn lookup_is_exported_under_its_own_name() {
    let mut out = [0 as c_char; 64];
    // SAFETY: the declaration in `firmware` matches the function, and the
    // arguments are two C strings and a buffer of the length given.
    let code = unsafe {
        firmware::phrase_book_lookup(
            c"es".as_ptr(),
            c"bill".as_ptr(),
            out.as_mut_ptr(),
            out.len(),
        )
    };
    assert_eq!(code, PB_OK);
    // SAFETY: the buffer started all NULs.
    let text = unsafe { CStr::from_ptr(out.as_ptr()) };
    assert_eq!(text.to_bytes(), b"La cuenta, por favor");
}
