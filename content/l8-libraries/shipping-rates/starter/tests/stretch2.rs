//! Stretch 2: the release's version number, and `quote_pence` deprecated
//! rather than removed.

// An `#[expect]` that nothing fulfils is an error in this file, so the test
// that calls `quote_pence` under `#[expect(deprecated)]` only builds once
// `quote_pence` is deprecated.
#![deny(unfulfilled_lint_expectations)]

mod callers;
mod source;

use l8_shipping_rates::{Carrier, Post, QuoteOptions, Speed};

#[test]
#[expect(
    deprecated,
    reason = "the old function must still work, with a warning"
)]
fn the_old_function_still_answers_as_post_does() {
    let options = QuoteOptions::default().with_speed(Speed::NextDay);
    for grams in [1, 100, 101, 750, 20_000, 20_001, 0] {
        assert_eq!(
            l8_shipping_rates::quote_pence(grams, &options),
            Post.price_pence(grams, &options),
            "for {grams} g"
        );
    }
}

/// The version in `RELEASE.txt`, trimmed.
fn release() -> String {
    source::crate_file("RELEASE.txt")
        .expect("write the new version number in RELEASE.txt, in the crate's folder")
        .trim()
        .to_string()
}

#[test]
fn cargo_toml_has_the_version_in_release_txt() {
    assert_eq!(
        env!("CARGO_PKG_VERSION"),
        release(),
        "the version in Cargo.toml should be the one in RELEASE.txt"
    );
}

#[test]
fn the_deprecation_says_since_which_version() {
    let attributes = source::attributes_of("pub fn quote_pence").join(" ");
    let since = format!("since=\"{}\"", env!("CARGO_PKG_VERSION"));
    assert!(
        attributes.contains("#[deprecated(") && attributes.contains(&since),
        "quote_pence needs #[deprecated(since = \"{}\", note = \"...\")]; its attributes are {attributes}",
        env!("CARGO_PKG_VERSION")
    );
}

#[test]
fn the_deprecation_note_names_the_replacement() {
    let attributes = source::attributes_of("pub fn quote_pence").join(" ");
    let note = attributes
        .find("note=\"")
        .map(|at| &attributes[at..])
        .unwrap_or_default();
    assert!(
        note.contains("price_pence"),
        "the deprecation's note should say what to call instead: Post's price_pence; its attributes are {attributes}"
    );
}
