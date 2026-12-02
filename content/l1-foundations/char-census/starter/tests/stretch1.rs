use l1_char_census::stretch1::{capitalise, initials, is_shouting};

#[test]
fn capitalises_a_plain_word_and_leaves_the_rest_alone() {
    assert_eq!(capitalise("rust"), "Rust");
    assert_eq!(capitalise("iPhone"), "IPhone");
    assert_eq!(capitalise("Already"), "Already");
}

#[test]
fn capitalises_a_word_that_starts_with_an_accented_letter() {
    assert_eq!(capitalise("élan"), "Élan");
    assert_eq!(capitalise("ñandú"), "Ñandú");
}

#[test]
fn capitalising_an_empty_word_gives_an_empty_string() {
    assert_eq!(capitalise(""), "");
}

#[test]
fn initials_keep_accented_letters_intact() {
    assert_eq!(initials("ada lovelace"), "AL");
    assert_eq!(initials("Zoë Åkesson"), "ZÅ");
    assert_eq!(initials("émile zola"), "ÉZ");
}

#[test]
fn initials_ignore_extra_spaces() {
    assert_eq!(initials("grace  brewster   hopper"), "GBH");
    assert_eq!(initials("  alan turing "), "AT");
    assert_eq!(initials(""), "");
}

#[test]
fn shouting_ignores_spaces_digits_and_punctuation() {
    assert!(is_shouting("WATCH OUT!"), "WATCH OUT!");
    assert!(is_shouting("ÉCOUTEZ-MOI 2 FOIS"), "ÉCOUTEZ-MOI 2 FOIS");
    assert!(!is_shouting("Watch out!"), "Watch out!");
    assert!(!is_shouting("ÉCOUTEz"), "ÉCOUTEz");
}

#[test]
fn text_without_any_letters_is_not_shouting() {
    assert!(!is_shouting(""), "empty text");
    assert!(!is_shouting("123 !?"), "123 !?");
    assert!(!is_shouting("🦀"), "a crab");
}
