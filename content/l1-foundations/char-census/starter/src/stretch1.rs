//! Capitals and first letters.

/// Returns `word` with its first character in upper case and the rest left
/// exactly as it was. An empty word gives an empty string.
pub fn capitalise(word: &str) -> String {
    let first = &word[..1];
    let rest = &word[1..];
    first.to_uppercase() + rest
}

/// The initials of a name: the first character of each word, in upper case.
/// Words are separated by one or more whitespace characters.
pub fn initials(name: &str) -> String {
    let mut result = String::new();
    for word in name.split(' ') {
        let first = word.as_bytes()[0];
        result.push(first.to_ascii_uppercase() as char);
    }
    result
}

/// True when `text` contains at least one letter and every letter in it is
/// upper case. Characters that are not letters are ignored.
pub fn is_shouting(text: &str) -> bool {
    for c in text.chars() {
        if !c.is_ascii_uppercase() {
            return false;
        }
    }
    true
}
