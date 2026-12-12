mod behaviour;

use l7_print_shop::pricing::{quote, Quote};
use l7_print_shop::Product;

#[test]
fn a_quote_is_setup_plus_printing() {
    assert_eq!(
        quote(Product::Flyers, 250),
        Quote {
            product: Product::Flyers,
            copies: 250,
            setup_pence: 1200,
            printing_pence: 2250,
            discount_pence: 0,
            total_pence: 3450,
        }
    );
}

#[test]
fn runs_of_500_and_1000_get_a_discount_off_the_printing() {
    let discount = |copies| quote(Product::Flyers, copies).discount_pence;
    assert_eq!(discount(499), 0);
    assert_eq!(discount(500), 450, "10% off 500 flyers' printing");
    assert_eq!(discount(1000), 1350, "15% off 1000 flyers' printing");
    assert_eq!(quote(Product::Flyers, 1000).total_pence, 1200 + 9000 - 1350);
}

#[test]
fn a_quote_shows_its_total_in_pounds_and_pence() {
    assert_eq!(quote(Product::Posters, 2).to_string(), "Posters x 2: £8.00");
    assert_eq!(
        quote(Product::BusinessCards, 101).to_string(),
        "Business cards x 101: £12.04"
    );
}

#[test]
fn a_quote_says_what_the_discount_saved() {
    assert_eq!(
        quote(Product::BusinessCards, 1000).to_string(),
        "Business cards x 1000: £42.00 (saved £6.00)"
    );
}
