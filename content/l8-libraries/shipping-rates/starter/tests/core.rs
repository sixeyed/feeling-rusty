//! Core: room to grow. `QuoteError` and `QuoteOptions` are marked
//! `#[non_exhaustive]`, and options are built with setters.

// A `_` arm after every variant is unreachable, and this makes that an
// error, unless `QuoteError` is `#[non_exhaustive]`: then, from outside the
// crate, the `_` arm is needed.
#![deny(unreachable_patterns)]

mod callers;
mod source;

use l8_shipping_rates::{Carrier, Post, QuoteError, QuoteOptions, Speed};

/// What a checkout tells its customer, with a `_` arm for reasons a later
/// release adds.
fn advice(error: &QuoteError) -> &'static str {
    match error {
        QuoteError::Unweighed => "weigh it first",
        QuoteError::TooHeavy { .. } => "split it into two",
        QuoteError::CoverTooHigh { .. } => "cover it yourself",
        _ => "ask us",
    }
}

#[test]
fn options_are_built_in_one_expression_one_setter_at_a_time() {
    let options = QuoteOptions::default()
        .with_speed(Speed::NextDay)
        .with_cover(2_500);
    assert_eq!(options.speed, Speed::NextDay);
    assert_eq!(options.cover_pence, 2_500);
    let covered = QuoteOptions::default().with_cover(800);
    assert_eq!(covered.speed, Speed::Standard);
    assert_eq!(covered.cover_pence, 800);
    let fast = covered.with_speed(Speed::NextDay);
    assert_eq!(fast.cover_pence, 800);
    assert_eq!(fast.with_speed(Speed::Standard).speed, Speed::Standard);
}

#[test]
fn built_options_are_priced_and_every_error_matched_with_room_for_more() {
    let options = QuoteOptions::default()
        .with_cover(2_550)
        .with_speed(Speed::NextDay);
    assert_eq!(Post.price_pence(500, &options), Ok(431));
    let none = QuoteOptions::default();
    let too_heavy = Post.price_pence(25_000, &none).unwrap_err();
    assert_eq!(advice(&too_heavy), "split it into two");
    let too_much_cover = Post.price_pence(500, &none.with_cover(60_000)).unwrap_err();
    assert_eq!(advice(&too_much_cover), "cover it yourself");
}

#[test]
fn quote_options_is_marked_non_exhaustive() {
    let attributes = source::attributes_of("pub struct QuoteOptions");
    assert!(
        attributes.iter().any(|a| a == "#[non_exhaustive]"),
        "`pub struct QuoteOptions` needs #[non_exhaustive] on it; its attributes are {attributes:?}"
    );
}

#[test]
fn an_example_shows_the_struct_literal_callers_can_no_longer_write() {
    let examples = source::examples();
    let literals: Vec<&source::Example> = examples
        .iter()
        .filter(|example| {
            let code: String = example.code.split_whitespace().collect();
            example.is("compile_fail")
                && code.contains("QuoteOptions{")
                && code.contains("speed:")
                && code.contains("cover_pence:")
        })
        .collect();
    assert!(
        !literals.is_empty(),
        "no example marked compile_fail builds QuoteOptions with a struct literal that names both fields, speed and cover_pence"
    );
    let missing = literals
        .iter()
        .map(|example| example.missing_imports(&["QuoteOptions", "Speed"]))
        .min_by_key(Vec::len)
        .unwrap_or_default();
    assert!(
        missing.is_empty(),
        "the compile_fail example uses {missing:?} without importing it, so it fails for that reason: bring it in with a `use`, or write its path, as in `l8_shipping_rates::Speed`"
    );
}
