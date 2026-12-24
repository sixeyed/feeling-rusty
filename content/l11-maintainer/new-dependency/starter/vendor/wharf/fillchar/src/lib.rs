//! A run of one character.

/// The space character.
pub const SPACE: char = ' ';

/// `count` copies of `c`.
pub fn fill(c: char, count: usize) -> String {
    std::iter::repeat(c).take(count).collect()
}
