//! Char census: small statistics about a piece of text.
//!
//! Everything here is measured in characters as a reader would count them,
//! never in bytes.

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

/// The number of characters in `text`.
pub fn char_count(text: &str) -> usize {
    text.chars().count()
}

/// The number of letters in `text`. Letters from any alphabet count, so
/// `é` and `ß` are letters; digits, spaces and punctuation are not.
pub fn letter_count(text: &str) -> usize {
    let mut count = 0;
    for c in text.chars() {
        if c.is_alphabetic() {
            count += 1;
        }
    }
    count
}

/// The number of words in `text`. Words are separated by one or more
/// whitespace characters (spaces, tabs or line breaks).
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// The width, in characters, of the widest line in `text`. Empty text has a
/// width of 0.
pub fn widest_line(text: &str) -> usize {
    let mut widest = 0;
    for line in text.lines() {
        widest = widest.max(line.chars().count());
    }
    widest
}
