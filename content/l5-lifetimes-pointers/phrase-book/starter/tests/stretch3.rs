use l5_phrase_book::parse_entry;
use l5_phrase_book::stretch3::{flashcard, price};

#[test]
fn a_price_has_a_decimal_comma_and_two_digits_of_cents() {
    assert_eq!(price(250), "2,50 EUR");
    assert_eq!(price(1200), "12,00 EUR");
    assert_eq!(price(5), "0,05 EUR");
}

#[test]
fn a_price_tag_belongs_to_the_caller() {
    let tags: Vec<String> = vec![price(180), price(99)];
    assert_eq!(tags, ["1,80 EUR", "0,99 EUR"]);
}

#[test]
fn a_flashcard_puts_the_two_halves_either_side_of_an_equals_sign() {
    assert_eq!(flashcard("thank you", "merci"), "thank you = merci");
    assert_eq!(flashcard("where is", "où est"), "where is = où est");
}

#[test]
fn a_flashcard_outlives_the_words_it_was_made_from() {
    let card: String = {
        let english = String::from("the bill");
        let french = String::from("l'addition");
        flashcard(&english, &french)
    };
    assert_eq!(card, "the bill = l'addition");
}

#[test]
fn a_flashcard_reads_back_as_an_entry() {
    let card = flashcard("good evening", "bonsoir");
    assert_eq!(parse_entry(&card), ("good evening", "bonsoir"));
}
