//! Search and highlight text without copying it.
//!
//! Everything here hands back slices of the text it was given wherever it
//! can, so searching a large document allocates almost nothing.

/// Every non-overlapping occurrence of `needle` in `text`, left to right.
/// An empty needle finds nothing.
///
/// The `'a` says the slices in the result borrow from `text`, and only from
/// `text`: the needle can be thrown away as soon as the call returns.
pub fn find_all<'a>(text: &'a str, needle: &str) -> Vec<&'a str> {
    todo!()
}

/// The first line of `text` that contains `needle`, without its line ending.
pub fn first_line_with<'a>(text: &'a str, needle: &str) -> Option<&'a str> {
    todo!()
}

/// If `part` is a slice of `text` (the very same bytes in memory, not just
/// equal characters), the byte offset where it starts. Otherwise `None`.
pub fn offset_of(text: &str, part: &str) -> Option<usize> {
    todo!()
}
