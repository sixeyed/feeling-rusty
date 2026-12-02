//! Capitals and first letters.

/// Returns `word` with its first character in upper case and the rest left
/// exactly as it was. An empty word gives an empty string.
pub fn capitalise(word: &str) -> String {
    let mut result = String::with_capacity(word.len());
    for (position, c) in word.chars().enumerate() {
        if position == 0 {
            result.extend(c.to_uppercase());
        } else {
            result.push(c);
        }
    }
    result
}

/// The initials of a name: the first character of each word, in upper case.
/// Words are separated by one or more whitespace characters.
pub fn initials(name: &str) -> String {
    let mut result = String::new();
    for word in name.split_whitespace() {
        if let Some(first) = word.chars().next() {
            result.extend(first.to_uppercase());
        }
    }
    result
}

/// True when `text` contains at least one letter and every letter in it is
/// upper case. Characters that are not letters are ignored.
pub fn is_shouting(text: &str) -> bool {
    let mut seen_letter = false;
    for c in text.chars() {
        if c.is_alphabetic() {
            if !c.is_uppercase() {
                return false;
            }
            seen_letter = true;
        }
    }
    seen_letter
}
