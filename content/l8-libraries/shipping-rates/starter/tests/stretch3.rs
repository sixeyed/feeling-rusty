//! Stretch 3: the rate cards keep working on Rust 1.75.

mod callers;
mod source;

use l8_shipping_rates::{Band, Carrier, Courier, Post, QuoteOptions};

fn card(bands: &[Band]) -> Vec<(u32, u32)> {
    bands
        .iter()
        .map(|band| (band.up_to_grams(), band.pence()))
        .collect()
}

#[test]
fn the_promise_of_rust_1_75_is_kept_not_moved_or_hidden() {
    let promised = env!("CARGO_PKG_RUST_VERSION");
    assert!(
        promised == "1.75" || promised == "1.75.0",
        "rust-version in Cargo.toml should still be 1.75, not {promised}"
    );
    let code = source::library_code();
    assert!(
        source::find_word(&code, "LazyLock").is_none(),
        "the library still uses LazyLock somewhere under src/, and it needs Rust 1.80"
    );
    for setting in ["incompatible_msrv", "msrv"] {
        assert!(
            source::find_word(&code, setting).is_none(),
            "src/ mentions `{setting}` outside a comment: keep the promise rather than quieten clippy"
        );
    }
    let manifest = source::crate_file("Cargo.toml").unwrap_or_default();
    assert!(
        !manifest.contains("incompatible_msrv") && !manifest.contains("incompatible-msrv"),
        "Cargo.toml mentions incompatible_msrv: keep the promise rather than quieten clippy"
    );
    for config in ["clippy.toml", ".clippy.toml"] {
        let text = source::crate_file(config).unwrap_or_default();
        let sets_msrv = text.lines().any(|line| {
            line.split_once('=')
                .is_some_and(|(key, _)| key.trim().trim_matches('"') == "msrv")
        });
        assert!(
            !sets_msrv,
            "{config} sets an msrv for clippy: rust-version in Cargo.toml is the one promise"
        );
    }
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
