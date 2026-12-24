//! How many columns of a terminal a piece of text takes up.
//!
//! ```
//! assert_eq!(glyphspan::width("tea"), 3);
//! ```

/// Characters that take two columns, as of Unicode 13.
const WIDE: &[(u32, u32)] = &[
    (0x1100, 0x115F),
    (0x2E80, 0x303E),
    (0x3041, 0x33FF),
    (0x3400, 0x4DBF),
    (0x4E00, 0x9FFF),
    (0xA000, 0xA4CF),
    (0xAC00, 0xD7A3),
    (0xF900, 0xFAFF),
    (0xFF00, 0xFF60),
    (0xFFE0, 0xFFE6),
];

/// The columns `c` takes: 2 for a wide character, 1 for any other.
pub fn char_width(c: char) -> usize {
    let c = u32::from(c);
    if WIDE.iter().any(|&(first, last)| first <= c && c <= last) {
        2
    } else {
        1
    }
}

/// The columns `text` takes.
pub fn width(text: &str) -> usize {
    text.chars().map(char_width).sum()
}
