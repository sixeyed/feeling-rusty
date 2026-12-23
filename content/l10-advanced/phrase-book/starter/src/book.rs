//! The phrases themselves, in plain safe Rust.

/// One phrase in one language, filed under a key such as `"thank-you"`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Phrase {
    language: String,
    key: String,
    text: String,
}

/// Every phrase the translator knows, by language and key.
#[derive(Debug, Clone, Default)]
pub struct PhraseBook {
    phrases: Vec<Phrase>,
}

/// The phrases the translator ships with: a key, then the phrase in English,
/// French, German and Spanish.
const STANDARD: [(&str, [&str; 4]); 5] = [
    ("hello", ["Hello", "Bonjour", "Guten Tag", "Hola"]),
    (
        "thank-you",
        ["Thank you", "Merci", "Danke schön", "Gracias"],
    ),
    (
        "station",
        [
            "Where is the station?",
            "Où est la gare ?",
            "Wo ist der Bahnhof?",
            "¿Dónde está la estación?",
        ],
    ),
    (
        "bill",
        [
            "The bill, please",
            "L'addition, s'il vous plaît",
            "Die Rechnung, bitte",
            "La cuenta, por favor",
        ],
    ),
    (
        "my-name",
        [
            "My name is {name}",
            "Je m'appelle {name}",
            "Ich heiße {name}",
            "Me llamo {name}",
        ],
    ),
];

/// The languages of `STANDARD`'s columns, in order.
const LANGUAGES: [&str; 4] = ["en", "fr", "de", "es"];

impl PhraseBook {
    /// An empty phrase book.
    pub fn new() -> PhraseBook {
        PhraseBook::default()
    }

    /// The phrase book the translator ships with: five phrases in English
    /// (`"en"`), French (`"fr"`), German (`"de"`) and Spanish (`"es"`).
    pub fn standard() -> PhraseBook {
        let mut book = PhraseBook::new();
        for (key, texts) in STANDARD {
            for (language, text) in LANGUAGES.iter().zip(texts) {
                book.add(language, key, text);
            }
        }
        book
    }

    /// Files `text` under `key` in `language`, replacing any phrase already
    /// filed there.
    pub fn add(&mut self, language: &str, key: &str, text: &str) {
        match self
            .phrases
            .iter_mut()
            .find(|phrase| phrase.language == language && phrase.key == key)
        {
            Some(phrase) => phrase.text = text.to_string(),
            None => self.phrases.push(Phrase {
                language: language.to_string(),
                key: key.to_string(),
                text: text.to_string(),
            }),
        }
    }

    /// The phrase filed under `key` in `language`, if there is one.
    pub fn phrase(&self, language: &str, key: &str) -> Option<&str> {
        self.phrases
            .iter()
            .find(|phrase| phrase.language == language && phrase.key == key)
            .map(|phrase| phrase.text.as_str())
    }

    /// The `"my-name"` phrase in `language` with `name` in place of
    /// `{name}`, if the book has that phrase in that language.
    pub fn introduce(&self, language: &str, name: &str) -> Option<String> {
        self.phrase(language, "my-name")
            .map(|text| text.replace("{name}", name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_book_has_every_phrase_in_every_language() {
        let book = PhraseBook::standard();
        for (key, _) in STANDARD {
            for language in LANGUAGES {
                assert!(book.phrase(language, key).is_some(), "{language} {key}");
            }
        }
    }

    #[test]
    fn add_replaces_a_phrase_already_there() {
        let mut book = PhraseBook::standard();
        book.add("en", "hello", "Hi");
        assert_eq!(book.phrase("en", "hello"), Some("Hi"));
    }

    #[test]
    fn introduce_fills_in_the_name() {
        let book = PhraseBook::standard();
        assert_eq!(
            book.introduce("de", "Ada").as_deref(),
            Some("Ich heiße Ada")
        );
    }
}
