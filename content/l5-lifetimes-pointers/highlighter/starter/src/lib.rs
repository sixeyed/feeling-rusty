//! Search and highlight text without copying it.
//!
//! Everything here hands back slices of the text it was given wherever it
//! can, so searching a large document allocates almost nothing.

/// Every non-overlapping occurrence of `needle` in `text`, left to right.
/// An empty needle finds nothing.
///
/// The `'t` says the slices in the result borrow from `text`, and only from
/// `text`: the needle can be thrown away as soon as the call returns.
pub fn find_all<'t>(text: &'t str, needle: &str) -> Vec<&'t str> {
    todo!("find every {needle:?} in {text:?}")
}

/// The first line of `text` that contains `needle`, without its line ending.
pub fn first_line_with<'t>(text: &'t str, needle: &str) -> Option<&'t str> {
    todo!("find the first line of {text:?} with {needle:?} in it")
}

/// Which of `needles` occurs earliest in `text`: that needle, and its match
/// in `text`. A tie goes to the needle listed first, and an empty needle
/// never matches.
///
/// The needle comes back borrowed from wherever the caller keeps it, with
/// `'n`, and the match from `text`, with `'t`: either one can be kept after
/// the other has gone.
pub fn find_first<'t, 'n>(text: &'t str, needles: &[&'n str]) -> Option<(&'n str, &'t str)> {
    todo!("find whichever of {needles:?} comes first in {text:?}")
}

/// If `part` is a slice of `text` (the very same bytes in memory, not just
/// equal characters), the byte offset where it starts. Otherwise `None`.
pub fn offset_of(text: &str, part: &str) -> Option<usize> {
    todo!("say where {part:?} starts inside {text:?}, if it does")
}
