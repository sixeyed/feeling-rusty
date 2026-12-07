//! Phrase book: the English to French phrase book on a traveller's phone.
//!
//! The book is a list of `(english, french)` pairs. Every function here
//! answers with words that are already in its input, as borrowed slices, so
//! nothing is copied. The bodies are right. Two of the signatures don't say
//! enough for the compiler to accept them.

/// Splits a line of the phrase book, `"thank you = merci"`, into its English
/// and French halves, with the spaces round the `=` trimmed. A line with no
/// `=` is all English, with an empty French half.
pub fn parse_entry(line: &str) -> (&str, &str) {
    match line.split_once('=') {
        Some((english, french)) => (english.trim(), french.trim()),
        None => (line.trim(), ""),
    }
}

/// The first word of a phrase, or `""` if it has none.
pub fn first_word(phrase: &str) -> &str {
    phrase.split_whitespace().next().unwrap_or("")
}

/// The entry that has `word` on either side, English or French.
pub fn entry_for(entries: &[(String, String)], word: &str) -> Option<&(String, String)> {
    entries
        .iter()
        .find(|(english, french)| english == word || french == word)
}

/// The French for an English word or phrase, if the book has it.
pub fn translate(entries: &[(String, String)], english: &str) -> Option<&str> {
    entries
        .iter()
        .find(|(from, _)| from == english)
        .map(|(_, french)| french.as_str())
}
