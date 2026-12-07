use l5_phrase_book::stretch1::{easier, translate_or};
use l5_phrase_book::translate;

fn entries() -> Vec<(String, String)> {
    vec![
        (String::from("hello"), String::from("bonjour")),
        (String::from("thank you"), String::from("merci")),
        (String::from("the bill"), String::from("l'addition")),
    ]
}

#[test]
fn easier_picks_the_phrase_with_fewer_words() {
    assert_eq!(easier("je voudrais un café", "un café"), "un café");
    assert_eq!(easier("merci", "merci beaucoup"), "merci");
}

#[test]
fn easier_picks_the_first_when_they_tie() {
    assert_eq!(easier("bonjour", "salut"), "bonjour");
    assert_eq!(easier("à demain", "à bientôt"), "à demain");
}

#[test]
fn easier_hands_back_one_of_the_two_phrases_not_a_copy() {
    let formal = String::from("je voudrais l'addition");
    let casual = String::from("l'addition");
    let pick: &str = easier(&formal, &casual);
    assert_eq!(pick.as_ptr(), casual.as_ptr());
    let pick: &str = easier(&casual, &formal);
    assert_eq!(pick.as_ptr(), casual.as_ptr());
}

// Shows what the shared lifetime costs the caller: the answer is used inside
// the block where the shorter-lived phrase lives. Any signature that compiles passes.
#[test]
fn easier_works_on_phrases_that_live_for_different_lengths_of_time() {
    let formal = String::from("pourriez-vous répéter s'il vous plaît");
    let said = {
        let casual = String::from("pardon ?");
        let pick = easier(&formal, &casual);
        pick.to_string()
    };
    assert_eq!(said, "pardon ?");
}

#[test]
fn translate_or_gives_the_translation_when_the_book_has_one() {
    let entries = entries();
    let said: &str = translate_or(&entries, "the bill", "je ne sais pas");
    assert_eq!(said, "l'addition");
    assert_eq!(said.as_ptr(), entries[2].1.as_ptr());
}

#[test]
fn translate_or_gives_the_fallback_when_the_book_has_none() {
    let entries = entries();
    let fallback = String::from("je ne comprends pas");
    let said = translate_or(&entries, "platform", &fallback);
    assert_eq!(said.as_ptr(), fallback.as_ptr());
    assert_eq!(translate(&entries, "platform"), None);
}

#[test]
fn what_to_say_outlives_the_word_you_looked_up() {
    let entries = entries();
    let said = {
        let typed = String::from("hello");
        translate_or(&entries, &typed, "pardon ?")
    };
    assert_eq!(said, "bonjour");
}
