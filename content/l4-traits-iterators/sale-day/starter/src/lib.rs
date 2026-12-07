//! A shop's sale day. Every discount is a rule that takes a price and gives
//! back the sale price, and the rules are closures.
//!
//! Prices are in pence.

/// Half price, with any half penny rounded down: 999 becomes 499.
pub fn half_price(price: u32) -> u32 {
    todo!("halve {price}, rounding down")
}

/// The total for a basket with `rule` applied to every price. A rule never
/// puts a price up: if it gives more than the marked price, the marked price
/// is charged.
pub fn sale_total(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32 {
    todo!("run each of {prices:?} through the rule and add them up")
}

/// How much `rule` saves on a basket, against its marked prices.
pub fn savings(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32 {
    todo!("work out what the rule saves on {prices:?}")
}

/// The total with `pence` taken off every price, and no price below zero.
pub fn money_off(prices: &[u32], pence: u32) -> u32 {
    todo!("take {pence} off each of {prices:?} with a closure and sale_total")
}
