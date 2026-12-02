//! Making new text out of old.

/// Shortens `text` to at most `max` characters. Text that already fits is
/// returned unchanged. Text that has to be cut ends with an ellipsis (`…`),
/// and the ellipsis counts as one of the `max` characters. `max` is at least 1.
pub fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut result = String::new();
    for c in text.chars().take(max.saturating_sub(1)) {
        result.push(c);
    }
    result.push('…');
    result
}

/// Adds spaces to the end of `text` until it is `width` characters wide.
/// Text that is already `width` characters or wider is returned unchanged.
pub fn pad_right(text: &str, width: usize) -> String {
    let padding = width.saturating_sub(text.chars().count());
    let mut result = text.to_string();
    for _ in 0..padding {
        result.push(' ');
    }
    result
}

/// Applies the ROT13 cipher: each of the letters `a` to `z` and `A` to `Z`
/// moves 13 places along the alphabet, wrapping round from `z` back to `a`
/// and keeping its case. Every other character is left as it is.
pub fn rot13(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for c in text.chars() {
        let rotated = match c {
            'a'..='z' => rotate(c, b'a'),
            'A'..='Z' => rotate(c, b'A'),
            _ => c,
        };
        result.push(rotated);
    }
    result
}

/// Moves an ASCII letter 13 places along its alphabet, where `first` is the
/// `a` or `A` that the alphabet starts from.
fn rotate(letter: char, first: u8) -> char {
    let position = letter as u8 - first;
    (first + (position + 13) % 26) as char
}
