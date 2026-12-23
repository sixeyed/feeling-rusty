//! The crate's side of the boundary with C: the C functions this crate
//! calls, and the functions the translator's firmware calls in this crate.

use std::ffi::{CStr, CString, c_char, c_int};
use std::fmt;
use std::ptr;

use crate::PhraseBook;

unsafe extern "C" {
    /// C's `size_t strlen(const char *s)`: the bytes before the first NUL.
    fn strlen(text: *const c_char) -> usize;
}

/// What can go wrong moving a phrase between Rust and C.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhraseError {
    /// The text has a NUL byte at byte `at`, so C would see it end there.
    InteriorNul { at: usize },
    /// The bytes from C are not UTF-8 after the first `valid_up_to` bytes.
    NotUtf8 { valid_up_to: usize },
}

impl fmt::Display for PhraseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PhraseError::InteriorNul { at } => write!(f, "the text has a NUL byte at byte {at}"),
            PhraseError::NotUtf8 { valid_up_to } => {
                write!(f, "the text is not UTF-8 after byte {valid_up_to}")
            }
        }
    }
}

impl std::error::Error for PhraseError {}

/// `text` as a C string: the same bytes with a NUL on the end.
///
/// Fails if `text` has a NUL of its own, since C would read the phrase as
/// ending there.
pub fn to_c(text: &str) -> Result<CString, PhraseError> {
    CString::new(text).map_err(|error| PhraseError::InteriorNul {
        at: error.nul_position(),
    })
}

/// How long C's `strlen` says `text` is: its length in bytes, not characters.
pub fn c_len(text: &str) -> Result<usize, PhraseError> {
    let text = to_c(text)?;
    // SAFETY: `text` is a CString, so the pointer is to a NUL-terminated
    // string, and `text` lives until the end of the function, after the call.
    Ok(unsafe { strlen(text.as_ptr()) })
}

/// Reads a string from C, which must be UTF-8.
///
/// # Safety
///
/// `text` must be non-null and point to a NUL-terminated string that stays
/// unchanged, and in place, for the length of the call.
pub unsafe fn from_c(text: *const c_char) -> Result<String, PhraseError> {
    // SAFETY: the caller promises a valid, NUL-terminated string.
    let text = unsafe { CStr::from_ptr(text) };
    match text.to_str() {
        Ok(text) => Ok(text.to_string()),
        Err(error) => Err(PhraseError::NotUtf8 {
            valid_up_to: error.valid_up_to(),
        }),
    }
}

/// Reads a string from C, putting U+FFFD in place of any bytes that are not
/// UTF-8.
///
/// # Safety
///
/// `text` must be non-null and point to a NUL-terminated string that stays
/// unchanged, and in place, for the length of the call.
pub unsafe fn from_c_lossy(text: *const c_char) -> String {
    // SAFETY: the caller promises a valid, NUL-terminated string.
    let text = unsafe { CStr::from_ptr(text) };
    text.to_string_lossy().into_owned()
}

/// `phrase_book_lookup` copied the phrase into `out`.
pub const PB_OK: c_int = 0;
/// One of the pointers was null.
pub const PB_NULL_POINTER: c_int = -1;
/// The language or key was not UTF-8.
pub const PB_NOT_UTF8: c_int = -2;
/// The phrase book has no phrase under that key in that language.
pub const PB_UNKNOWN_PHRASE: c_int = -3;
/// The phrase and its NUL don't fit in `out_len` bytes.
pub const PB_TOO_SMALL: c_int = -4;

/// Reads a language or key from C, for a function that answers with a code.
///
/// # Safety
///
/// `text` must be null or point to a NUL-terminated string that stays
/// unchanged, and in place, for the length of the call.
unsafe fn argument(text: *const c_char) -> Result<String, c_int> {
    if text.is_null() {
        return Err(PB_NULL_POINTER);
    }
    // SAFETY: not null, and the caller promises the rest.
    unsafe { from_c(text) }.map_err(|_| PB_NOT_UTF8)
}

/// Copies the phrase filed under `key` in `language` into `out`, with a NUL
/// after it, and returns `PB_OK`; or returns one of the other `PB_` codes
/// and writes nothing.
///
/// ```c
/// int phrase_book_lookup(const char *language, const char *key, char *out, size_t out_len);
/// ```
///
/// # Safety
///
/// Each pointer must be null or valid: `language` and `key` point to
/// NUL-terminated strings, and `out` to at least `out_len` bytes the caller
/// lets this function write. `out` may even overlap `language` or `key`,
/// since both are copied before anything is written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phrase_book_lookup(
    language: *const c_char,
    key: *const c_char,
    out: *mut c_char,
    out_len: usize,
) -> c_int {
    if out.is_null() {
        return PB_NULL_POINTER;
    }
    // SAFETY: the caller promises each is null or a valid C string.
    let (language, key) = match unsafe { (argument(language), argument(key)) } {
        (Ok(language), Ok(key)) => (language, key),
        (Err(code), _) | (_, Err(code)) => return code,
    };
    let book = PhraseBook::standard();
    let Some(text) = book.phrase(&language, &key) else {
        return PB_UNKNOWN_PHRASE;
    };
    if text.len() >= out_len {
        return PB_TOO_SMALL;
    }
    // SAFETY: `out` has room for `out_len` bytes, which is more than
    // `text.len()`, so the text and the NUL after it both fit. `text` is in
    // the phrase book this call built, which the caller can't point into, so
    // the two don't overlap.
    unsafe {
        ptr::copy_nonoverlapping(text.as_ptr().cast::<c_char>(), out, text.len());
        out.add(text.len()).write(0);
    }
    PB_OK
}

/// Hands a Rust string to C, which owns it until it gives it back to
/// `phrase_book_free_string`.
fn hand_out(text: &str) -> *mut c_char {
    to_c(text).map_or(ptr::null_mut(), CString::into_raw)
}

/// The phrase filed under `key` in `language`, as a new C string, or null if
/// there's no such phrase or either argument is null or not UTF-8.
///
/// The caller owns the string and frees it with `phrase_book_free_string`.
///
/// ```c
/// char *phrase_book_translate(const char *language, const char *key);
/// ```
///
/// # Safety
///
/// `language` and `key` must each be null or point to a NUL-terminated
/// string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phrase_book_translate(
    language: *const c_char,
    key: *const c_char,
) -> *mut c_char {
    // SAFETY: the caller promises each is null or a valid C string.
    let (Ok(language), Ok(key)) = (unsafe { argument(language) }, unsafe { argument(key) }) else {
        return ptr::null_mut();
    };
    PhraseBook::standard()
        .phrase(&language, &key)
        .map_or(ptr::null_mut(), hand_out)
}

/// The `"my-name"` phrase in `language` with `name` filled in, as a new C
/// string, or null if there's no such phrase or either argument is null or
/// not UTF-8.
///
/// The caller owns the string and frees it with `phrase_book_free_string`.
///
/// ```c
/// char *phrase_book_introduce(const char *language, const char *name);
/// ```
///
/// # Safety
///
/// `language` and `name` must each be null or point to a NUL-terminated
/// string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phrase_book_introduce(
    language: *const c_char,
    name: *const c_char,
) -> *mut c_char {
    // SAFETY: the caller promises each is null or a valid C string.
    let (Ok(language), Ok(name)) = (unsafe { argument(language) }, unsafe { argument(name) })
    else {
        return ptr::null_mut();
    };
    PhraseBook::standard()
        .introduce(&language, &name)
        .map_or(ptr::null_mut(), |text| hand_out(&text))
}

/// Takes back a string that `phrase_book_translate` or
/// `phrase_book_introduce` handed out, and frees it. Does nothing with null.
///
/// ```c
/// void phrase_book_free_string(char *text);
/// ```
///
/// # Safety
///
/// `text` must be null, or a pointer one of those functions returned that
/// hasn't been freed yet. It must not be used again afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn phrase_book_free_string(text: *mut c_char) {
    if text.is_null() {
        return;
    }
    // SAFETY: the caller promises `text` came from `CString::into_raw` in
    // `hand_out` and hasn't been freed, so it's ours to take back once.
    drop(unsafe { CString::from_raw(text) });
}
