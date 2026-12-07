//! Picking between two ways of saying something.

use crate::translate;

/// Of two ways of saying the same thing, the one with fewer words. If they
/// have the same number of words, the first.
pub fn easier<'a>(first: &'a str, second: &'a str) -> &'a str {
    if second.split_whitespace().count() < first.split_whitespace().count() {
        second
    } else {
        first
    }
}

/// The French for `english` if the book has it; if not, `fallback`, something
/// the traveller can say instead.
pub fn translate_or<'a>(
    entries: &'a [(String, String)],
    english: &str,
    fallback: &'a str,
) -> &'a str {
    translate(entries, english).unwrap_or(fallback)
}
