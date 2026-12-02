//! How often each letter of the English alphabet appears.

/// Counts the letters `a` to `z` in `text`, ignoring case. Entry 0 of the
/// result is the count for `a`, entry 25 is the count for `z`. Every other
/// character is skipped, including accented letters such as `é`.
pub fn letter_frequencies(text: &str) -> [u32; 26] {
    let mut counts = [0; 26];
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            let index = (c.to_ascii_lowercase() as u8 - b'a') as usize;
            counts[index] += 1;
        }
    }
    counts
}

/// The most common of the letters `a` to `z` in `text`, in lower case. When
/// several letters are equally common the one earliest in the alphabet wins.
/// Returns `'?'` if `text` has none of those letters at all.
pub fn most_common_letter(text: &str) -> char {
    let counts = letter_frequencies(text);
    let mut best = 0;
    for (index, &count) in counts.iter().enumerate() {
        if count > counts[best] {
            best = index;
        }
    }
    if counts[best] == 0 {
        '?'
    } else {
        (b'a' + best as u8) as char
    }
}

/// The percentage of the characters in `text` that are letters (of any
/// alphabet), rounded down to a whole number. Empty text gives 0.
pub fn letter_percentage(text: &str) -> u32 {
    let total = crate::char_count(text);
    if total == 0 {
        return 0;
    }
    (crate::letter_count(text) * 100 / total) as u32
}
