//! Stretch 3: the rate cards keep working on Rust 1.75.

mod callers;

use l8_shipping_rates::{Band, Carrier, Courier, Post, QuoteOptions};

fn card(bands: &[Band]) -> Vec<(u32, u32)> {
    bands
        .iter()
        .map(|band| (band.up_to_grams(), band.pence()))
        .collect()
}

#[test]
fn the_promise_in_cargo_toml_is_still_rust_1_75() {
    let promised = env!("CARGO_PKG_RUST_VERSION");
    assert!(
        promised == "1.75" || promised == "1.75.0",
        "rust-version in Cargo.toml should still be 1.75, not {promised}"
    );
}

#[test]
fn each_rate_card_is_read_once_and_kept() {
    assert!(std::ptr::eq(Post.bands(), Post.bands()));
    assert!(std::ptr::eq(Courier.bands(), Courier.bands()));
    let from_a_thread = std::thread::spawn(|| Post.bands().as_ptr() as usize)
        .join()
        .expect("the thread finishes");
    assert_eq!(from_a_thread, Post.bands().as_ptr() as usize);
}

#[test]
fn the_rate_cards_are_the_carriers_tables() {
    assert_eq!(
        card(Post.bands()),
        [
            (100, 85),
            (750, 155),
            (2_000, 310),
            (10_000, 720),
            (20_000, 1_150)
        ]
    );
    assert_eq!(
        card(Courier.bands()),
        [(1_000, 450), (5_000, 620), (15_000, 890), (30_000, 1_290)]
    );
}

#[test]
fn prices_come_from_the_band_a_weight_fits_in() {
    let options = QuoteOptions::default();
    assert_eq!(Post.price_pence(100, &options), Ok(85));
    assert_eq!(Post.price_pence(101, &options), Ok(155));
    assert_eq!(Courier.price_pence(30_000, &options), Ok(1_290));
    assert!(Courier.price_pence(30_001, &options).is_err());
}
