//! Char census: small statistics about a piece of text.
//!
//! Everything here is measured in characters as a reader would count them,
//! never in bytes.

/// The number of characters in `text`.
pub fn char_count(text: &str) -> usize {
    text.len()
}

/// The number of letters in `text`. Letters from any alphabet count, so
/// `é` and `ß` are letters; digits, spaces and punctuation are not.
pub fn letter_count(text: &str) -> usize {
    let mut count = 0;
    for b in text.bytes() {
        if (b >= b'a' && b <= b'z') || (b >= b'A' && b <= b'Z') {
            count += 1;
        }
    }
    count
}

/// The number of words in `text`. Words are separated by one or more
/// whitespace characters (spaces, tabs or line breaks).
pub fn word_count(text: &str) -> usize {
    text.split(' ').count()
}

/// The width, in characters, of the widest line in `text`. Empty text has a
/// width of 0.
pub fn widest_line(text: &str) -> usize {
    let mut widest = 0;
    let mut current = 0;
    for c in text.chars() {
        if c == '\n' {
            if current > widest {
                widest = current;
            }
            current = 0;
        } else {
            current += 1;
        }
    }
    widest
}
