//! A shop's sale day. Every discount is a rule that takes a price and gives
//! back the sale price, and the rules are closures: passed in, counted, used
//! once, and made by other functions.
//!
//! Prices are in pence.

/// Half price, with any half penny rounded down: 999 becomes 499.
pub fn half_price(price: u32) -> u32 {
    price / 2
}

/// The total for a basket with `rule` applied to every price. A rule never
/// puts a price up: if it gives more than the marked price, the marked price
/// is charged.
pub fn sale_total(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32 {
    let mut total = 0;
    for &price in prices {
        total += rule(price).min(price);
    }
    total
}

/// How much `rule` saves on a basket, against its marked prices.
pub fn savings(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32 {
    sale_total(prices, |price| price) - sale_total(prices, rule)
}

/// The total with `pence` taken off every price, and no price below zero.
pub fn money_off(prices: &[u32], pence: u32) -> u32 {
    sale_total(prices, |price| price.saturating_sub(pence))
}

/// Rings up a basket in order, running each price through `rule`, and returns
/// the prices charged. A rule never puts a price up.
pub fn ring_up(prices: &[u32], mut rule: impl FnMut(u32) -> u32) -> Vec<u32> {
    let mut receipt = Vec::new();
    for &price in prices {
        receipt.push(rule(price).min(price));
    }
    receipt
}

/// Three for two: every third item rung up is free.
pub fn three_for_two(prices: &[u32]) -> Vec<u32> {
    let mut scanned = 0;
    ring_up(prices, |price| {
        scanned += 1;
        if scanned % 3 == 0 {
            0
        } else {
            price
        }
    })
}

/// A voucher for money off a whole basket. It can be handed in once.
#[derive(Debug, PartialEq)]
pub struct Voucher {
    pub code: String,
    pub pence: u32,
}

impl Voucher {
    /// Makes a voucher worth `pence`.
    pub fn new(code: &str, pence: u32) -> Voucher {
        Voucher {
            code: code.to_string(),
            pence,
        }
    }

    /// Hands the voucher in, giving its value. The voucher is gone afterwards.
    pub fn redeem(self) -> u32 {
        self.pence
    }
}

/// The total for a basket at marked prices, with `voucher` applied once to
/// the whole total. A voucher never puts the total up.
pub fn checkout(prices: &[u32], voucher: impl FnOnce(u32) -> u32) -> u32 {
    let total = sale_total(prices, |price| price);
    voucher(total).min(total)
}

/// A rule that redeems `voucher` against a total of at least `min_spend`, and
/// leaves a smaller total alone. It can only be used once.
pub fn with_voucher(voucher: Voucher, min_spend: u32) -> impl FnOnce(u32) -> u32 {
    move |total| {
        if total >= min_spend {
            total.saturating_sub(voucher.redeem())
        } else {
            total
        }
    }
}

/// A rule that takes `percent` off a price, rounding the discount down.
pub fn percent_off(percent: u32) -> impl Fn(u32) -> u32 {
    move |price| price - price * percent.min(100) / 100
}

/// A rule that applies `first`, then `second` to the result.
pub fn both(first: impl Fn(u32) -> u32, second: impl Fn(u32) -> u32) -> impl Fn(u32) -> u32 {
    move |price| second(first(price))
}
