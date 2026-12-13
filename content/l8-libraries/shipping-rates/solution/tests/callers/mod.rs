//! The callers: code from the three shops' checkouts, as they call version
//! 1.4.0. Every stage's tests include this module, so a change that would
//! stop a shop's code compiling, or change its answers, fails every stage.

use l8_shipping_rates::{QuoteError, QuoteOptions, Speed};

/// The bookshop's checkout. It sends everything by post, as 1.4.0 did.
#[expect(deprecated, reason = "the shops still call 1.4.0's function")]
fn bookshop_checkout(grams: u32, next_day: bool) -> Result<u32, QuoteError> {
    let mut options = QuoteOptions::default();
    if next_day {
        options.speed = Speed::NextDay;
    }
    l8_shipping_rates::quote_pence(grams, &options)
}

/// The cheese maker's quote, with cover for what the cheese is worth.
#[expect(deprecated, reason = "the shops still call 1.4.0's function")]
fn cheese_maker_quote(grams: u32, worth_pence: u32) -> Result<u32, QuoteError> {
    let mut options = QuoteOptions::default();
    options.cover_pence = worth_pence;
    l8_shipping_rates::quote_pence(grams, &options)
}

/// The plant nursery's message for a quote that fails.
fn nursery_message(error: &QuoteError) -> String {
    match error {
        QuoteError::TooHeavy { limit_grams, .. } => {
            format!("We can send up to {} kg in one box.", limit_grams / 1000)
        }
        _ => format!("We can't price that: {error}."),
    }
}

#[test]
fn the_bookshop_prices_a_paperback_for_next_day() {
    assert_eq!(bookshop_checkout(320, true), Ok(405));
}

#[test]
fn the_nursery_explains_a_tree_that_is_too_heavy() {
    let error = bookshop_checkout(25_000, false).unwrap_err();
    assert_eq!(
        nursery_message(&error),
        "We can send up to 20 kg in one box."
    );
    let error = bookshop_checkout(0, false).unwrap_err();
    assert_eq!(
        nursery_message(&error),
        "We can't price that: the shipment hasn't been weighed."
    );
}

#[test]
fn the_cheese_maker_covers_a_whole_wheel() {
    assert_eq!(cheese_maker_quote(9_000, 18_000), Ok(900));
}
