use std::str::FromStr;

use l4_paint_mixer::stretch2::{read_order, OrderError, ParseColourError, Tin};
use l4_paint_mixer::Rgb;

#[test]
fn parse_reads_a_hex_colour() {
    assert_eq!("#ff8800".parse::<Rgb>(), Ok(Rgb::from((255, 136, 0))));
    let navy: Rgb = "#000080".parse().unwrap();
    assert_eq!(navy, Rgb::from((0, 0, 128)));
}

#[test]
fn from_str_reads_hex_in_either_case() {
    assert_eq!(Rgb::from_str("#FF8800"), Ok(Rgb::from((255, 136, 0))));
    assert_eq!(Rgb::from_str("#aBcDeF"), Ok(Rgb::from((0xab, 0xcd, 0xef))));
}

#[test]
fn text_without_a_hash_is_missing_hash() {
    assert_eq!("ff8800".parse::<Rgb>(), Err(ParseColourError::MissingHash));
    assert_eq!("".parse::<Rgb>(), Err(ParseColourError::MissingHash));
}

#[test]
fn a_character_that_is_not_hex_is_a_bad_digit() {
    assert_eq!(
        "#ff88zz".parse::<Rgb>(),
        Err(ParseColourError::BadDigit('z'))
    );
    assert_eq!(
        "#ff 880".parse::<Rgb>(),
        Err(ParseColourError::BadDigit(' '))
    );
    // `from_str_radix` would accept a `+` sign, but it isn't a hex digit.
    assert_eq!(
        "#+f+f+f".parse::<Rgb>(),
        Err(ParseColourError::BadDigit('+'))
    );
    assert_eq!("#ff€8".parse::<Rgb>(), Err(ParseColourError::BadDigit('€')));
}

#[test]
fn anything_but_six_hex_digits_is_the_wrong_length() {
    assert_eq!("#f80".parse::<Rgb>(), Err(ParseColourError::WrongLength(3)));
    assert_eq!(
        "#ff8800ff".parse::<Rgb>(),
        Err(ParseColourError::WrongLength(8))
    );
    assert_eq!("#".parse::<Rgb>(), Err(ParseColourError::WrongLength(0)));
}

#[test]
fn a_colour_error_converts_into_an_order_error() {
    assert_eq!(
        OrderError::from(ParseColourError::MissingHash),
        OrderError::Colour(ParseColourError::MissingHash)
    );
    let error: OrderError = ParseColourError::WrongLength(3).into();
    assert_eq!(error, OrderError::Colour(ParseColourError::WrongLength(3)));
}

#[test]
fn read_order_reads_a_colour_and_litres_or_says_which_was_wrong() {
    assert_eq!(
        read_order("#ff8800 5"),
        Ok(Tin {
            colour: Rgb::from((255, 136, 0)),
            litres: 5
        })
    );
    assert_eq!(
        read_order("orange 5"),
        Err(OrderError::Colour(ParseColourError::MissingHash))
    );
    match read_order("#ff8800 five") {
        Err(OrderError::Litres(_)) => {}
        other => panic!("expected a Litres error, got {other:?}"),
    }
    match read_order("#ff8800") {
        Err(OrderError::Litres(_)) => {}
        other => panic!("expected a Litres error, got {other:?}"),
    }
}
