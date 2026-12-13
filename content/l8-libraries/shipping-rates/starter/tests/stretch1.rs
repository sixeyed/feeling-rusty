//! Stretch 1: `Carrier` is sealed, and gains a method.

mod callers;
mod source;

use l8_shipping_rates::{Carrier, Courier, Post, QuoteOptions};

#[test]
fn post_is_untracked_and_the_courier_is_tracked() {
    assert!(!Post.tracked());
    assert!(Courier.tracked());
}

#[test]
fn a_checkout_lists_every_carrier_through_the_trait() {
    let carriers: [&dyn Carrier; 2] = [&Post, &Courier];
    let options = QuoteOptions::default();
    let lines: Vec<String> = carriers
        .iter()
        .map(|carrier| {
            let tracking = if carrier.tracked() {
                "tracked"
            } else {
                "untracked"
            };
            let pence = carrier.price_pence(2_000, &options).unwrap_or_default();
            format!("{} ({tracking}): {pence}p", carrier.name())
        })
        .collect();
    assert_eq!(lines, ["Post (untracked): 310p", "Courier (tracked): 620p"]);
}

#[test]
fn carrier_is_sealed_by_a_supertrait_in_a_private_module() {
    if let Some(problem) = source::why_not_sealed("Carrier") {
        panic!("Carrier isn't sealed: {problem}");
    }
}

#[test]
fn an_example_shows_another_crate_failing_to_implement_carrier() {
    let shown = source::examples().iter().any(|example| {
        let code = &example.code;
        example.is("compile_fail")
            && code.contains("impl")
            && code.contains("Carrier for")
            && ["fn name", "fn bands", "fn tracked"]
                .iter()
                .all(|method| code.contains(method))
            && example.imports_what_it_uses(&["Carrier", "Band"])
    });
    assert!(
        shown,
        "no example marked compile_fail implements Carrier for a type of its own, with all three of name, bands and tracked, and imports each type it uses"
    );
}
