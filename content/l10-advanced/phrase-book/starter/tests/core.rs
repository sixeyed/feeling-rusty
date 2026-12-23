use l10_phrase_book::PhraseBook;
use l10_phrase_book::ffi::{PhraseError, c_len, to_c};

#[test]
fn to_c_keeps_every_byte_and_adds_a_nul() {
    let text = to_c("Où est la gare ?").expect("no NUL in this phrase");
    assert_eq!(text.as_bytes(), "Où est la gare ?".as_bytes());
    assert_eq!(text.as_bytes_with_nul().last(), Some(&0));
}

#[test]
fn to_c_refuses_an_interior_nul_and_says_where() {
    assert_eq!(
        to_c("Tea\0for two"),
        Err(PhraseError::InteriorNul { at: 3 })
    );
}

#[test]
fn c_len_counts_bytes_not_characters() {
    assert_eq!(c_len("Danke schön"), Ok(12));
    assert_eq!(c_len("¿Dónde está la estación?"), Ok(28));
}

#[test]
fn c_len_agrees_with_rust_on_every_standard_phrase() {
    let book = PhraseBook::standard();
    for language in ["en", "fr", "de", "es"] {
        for key in ["hello", "thank-you", "station", "bill", "my-name"] {
            let text = book.phrase(language, key).expect("a standard phrase");
            assert_eq!(c_len(text), Ok(text.len()), "{language} {key}: {text}");
        }
    }
}

#[test]
fn c_len_of_an_empty_phrase_is_zero() {
    assert_eq!(c_len(""), Ok(0));
}

#[test]
fn c_len_refuses_an_interior_nul() {
    assert_eq!(c_len("ab\0c"), Err(PhraseError::InteriorNul { at: 2 }));
}
