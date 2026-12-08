//! Picking between two ways of saying something.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch1;`.

use crate::translate;

/// Of two ways of saying the same thing, the one with fewer words. If they
/// have the same number of words, the first.
pub fn easier(first: &str, second: &str) -> &str {
    if second.split_whitespace().count() < first.split_whitespace().count() {
        second
    } else {
        first
    }
}

/// The French for `english` if the book has it; if not, `fallback`, something
/// the traveller can say instead.
pub fn translate_or(entries: &[(String, String)], english: &str, fallback: &str) -> &str {
    translate(entries, english).unwrap_or(fallback)
}
