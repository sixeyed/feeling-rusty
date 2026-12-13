mod behaviour;

use l7_print_shop::{parse_line, quote, Basket, Job, OrderError, Product, Quote};

#[test]
fn callers_reach_every_type_from_the_crate_root() {
    let job: Job = Job::new(Product::Flyers, 250).unwrap();
    let mut basket: Basket = Basket::new();
    basket.add(job);
    let quotes: Vec<Quote> = basket.quotes();
    assert_eq!(quotes[0].total_pence, 3450);
    let error: OrderError = Job::new(Product::Flyers, 0).unwrap_err();
    assert_eq!(error, OrderError::NoCopies);
}

#[test]
fn callers_reach_every_function_from_the_crate_root() {
    assert_eq!(parse_line("250 flyers"), Job::new(Product::Flyers, 250));
    assert_eq!(quote(Product::Flyers, 250).total_pence, 3450);
}

#[test]
fn the_short_paths_name_the_same_items_as_the_long_ones() {
    let job: l7_print_shop::orders::line::Job =
        l7_print_shop::Job::new(Product::Posters, 2).unwrap();
    let mut basket: l7_print_shop::orders::basket::Basket = l7_print_shop::Basket::new();
    basket.add(job);
    let quoted: l7_print_shop::pricing::Quote = l7_print_shop::quote(Product::Posters, 2);
    assert_eq!(basket.quotes(), [quoted]);
    let error: l7_print_shop::orders::OrderError = l7_print_shop::OrderError::NoCopies;
    assert_eq!(l7_print_shop::parse_line("0 posters"), Err(error));
}
