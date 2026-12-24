//! How many columns of a terminal a piece of text takes up.
//!
//! ```
//! assert_eq!(glyphspan::width("tea"), 3);
//! assert_eq!(glyphspan::width("日本"), 4);
//! ```

include!(concat!(env!("OUT_DIR"), "/wide.rs"));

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

#[cfg(test)]
mod tests {
    #[test]
    fn counts_wide_characters_twice() {
        assert_eq!(super::width("a日b"), 4);
    }
}
