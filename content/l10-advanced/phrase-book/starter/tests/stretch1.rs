mod common;

use common::FromC;
use l10_phrase_book::ffi::{PhraseError, from_c, from_c_lossy};

#[test]
fn from_c_reads_utf8_text() {
    let typed = FromC::new("Grüß Gott\0".as_bytes());
    // SAFETY: `typed` is a NUL-terminated string that outlives the call.
    assert_eq!(
        unsafe { from_c(typed.as_ptr()) },
        Ok("Grüß Gott".to_string())
    );
}

#[test]
fn from_c_stops_at_the_first_nul() {
    let typed = FromC::new(b"Merci\0beaucoup\0");
    // SAFETY: as above.
    assert_eq!(unsafe { from_c(typed.as_ptr()) }, Ok("Merci".to_string()));
}

#[test]
fn from_c_refuses_latin1_and_says_where() {
    // "Café au lait" from a keyboard that sends Latin-1, where é is one byte, 0xE9.
    let typed = FromC::new(b"Caf\xe9 au lait\0");
    // SAFETY: as above.
    assert_eq!(
        unsafe { from_c(typed.as_ptr()) },
        Err(PhraseError::NotUtf8 { valid_up_to: 3 })
    );
}

#[test]
fn from_c_reads_an_empty_string() {
    let typed = FromC::new(b"\0");
    // SAFETY: as above.
    assert_eq!(unsafe { from_c(typed.as_ptr()) }, Ok(String::new()));
}

#[test]
fn from_c_lossy_replaces_what_is_not_utf8() {
    let typed = FromC::new(b"Caf\xe9 au lait\0");
    // SAFETY: as above.
    assert_eq!(
        unsafe { from_c_lossy(typed.as_ptr()) },
        "Caf\u{FFFD} au lait"
    );
}

#[test]
fn from_c_lossy_keeps_utf8_as_it_is() {
    let typed = FromC::new("¿Dónde está la estación?\0".as_bytes());
    // SAFETY: as above.
    assert_eq!(
        unsafe { from_c_lossy(typed.as_ptr()) },
        "¿Dónde está la estación?"
    );
}
