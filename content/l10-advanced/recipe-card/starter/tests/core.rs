use std::cell::Cell;
use std::num::NonZeroU8;

use l10_recipe_card::field;

const FLAPJACK: &str = "title: Flapjack
serves: 12
oven_temperature: 180
minutes: 25";

#[test]
fn reads_a_number_from_its_line() {
    let serves: Option<u32> = field!(FLAPJACK, serves: u32);
    assert_eq!(serves, Some(12));
    let minutes: Option<u64> = field!(FLAPJACK, minutes: u64);
    assert_eq!(minutes, Some(25));
}

#[test]
fn reads_text_as_a_string() {
    let title: Option<String> = field!(FLAPJACK, title: String);
    assert_eq!(title.as_deref(), Some("Flapjack"));
}

#[test]
fn a_missing_field_or_a_value_that_does_not_parse_is_none() {
    let price: Option<u32> = field!(FLAPJACK, price: u32);
    assert_eq!(price, None);
    let title: Option<u32> = field!(FLAPJACK, title: u32);
    assert_eq!(title, None, "\"Flapjack\" isn't a number");
    let oven: Option<i8> = field!(FLAPJACK, oven_temperature: i8);
    assert_eq!(oven, None, "180 is too big for an i8");
}

#[test]
fn the_name_must_match_the_whole_name_before_the_colon() {
    let card = "oven_temperature: 180\noven: fan\n  serves :  6  ";
    let oven: Option<String> = field!(card, oven: String);
    assert_eq!(oven.as_deref(), Some("fan"));
    let serves: Option<u32> = field!(card, serves: u32);
    assert_eq!(serves, Some(6));
}

#[test]
fn the_name_is_a_word_in_the_call_not_a_variable() {
    let serves = "minutes";
    let found: Option<u32> = field!(FLAPJACK, serves: u32);
    assert_eq!(found, Some(12), "field! read the line called `serves`");
    assert_eq!(serves, "minutes");
}

#[test]
fn the_type_can_be_a_path_of_several_words() {
    let serves: Option<NonZeroU8> = field!(FLAPJACK, serves: std::num::NonZeroU8);
    assert_eq!(serves, NonZeroU8::new(12));
    let nobody: Option<NonZeroU8> = field!("serves: 0", serves: std::num::NonZeroU8);
    assert_eq!(nobody, None);
}

#[test]
fn the_card_can_be_any_expression_and_is_worked_out_once() {
    let cards = ["serves: 4", "serves: 8"];
    let picked = Cell::new(0);
    let next_card = || {
        picked.set(picked.get() + 1);
        cards[picked.get() - 1]
    };
    let first: Option<u32> = field!(next_card(), serves: u32);
    assert_eq!(first, Some(4));
    assert_eq!(
        picked.get(),
        1,
        "the card's expression was worked out more than once"
    );
    let second: Option<u32> = field!(cards[1].trim(), serves: u32);
    assert_eq!(second, Some(8));
}
