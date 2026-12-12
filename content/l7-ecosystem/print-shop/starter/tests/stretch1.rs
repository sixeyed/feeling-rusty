mod behaviour;

use l7_print_shop::orders::basket::Basket;
use l7_print_shop::orders::line::{parse_line, Job};
use l7_print_shop::orders::OrderError;
use l7_print_shop::pricing::quote;
use l7_print_shop::Product;

#[test]
fn parse_line_reads_a_count_and_a_product() {
    let job: Job = parse_line("250 Flyers").unwrap();
    let mut basket = Basket::new();
    basket.add(job);
    assert_eq!(basket.quotes(), [quote(Product::Flyers, 250)]);
}

#[test]
fn parse_line_says_what_it_couldnt_read() {
    assert_eq!(parse_line("250"), Err(OrderError::MissingProduct));
    assert_eq!(
        parse_line("lots flyers"),
        Err(OrderError::BadCount(String::from("lots")))
    );
    assert_eq!(
        parse_line("50 menus"),
        Err(OrderError::UnknownProduct(String::from("menus")))
    );
}

#[test]
fn a_basket_quotes_each_job_in_the_order_it_was_added() {
    let mut basket = Basket::new();
    basket.add_line("1 poster").unwrap();
    basket.add_line("100 business cards").unwrap();
    assert_eq!(
        basket.quotes(),
        [
            quote(Product::Posters, 1),
            quote(Product::BusinessCards, 100)
        ]
    );
}

#[test]
fn delivery_is_free_once_the_jobs_come_to_fifty_pounds() {
    let mut basket = Basket::new();
    basket.add_line("2 posters").unwrap();
    assert_eq!(basket.delivery_pence(), 495);
    assert_eq!(basket.total_pence(), 800 + 495);
    basket.add_line("28 posters").unwrap();
    assert_eq!(
        basket.delivery_pence(),
        0,
        "£8.00 and £47.00 come to over £50"
    );
    assert_eq!(basket.total_pence(), 800 + 4700);
}

#[test]
fn a_line_that_cant_be_read_adds_nothing_to_the_basket() {
    let mut basket = Basket::new();
    basket.add_line("2 posters").unwrap();
    assert_eq!(
        basket.add_line("2 menus"),
        Err(OrderError::UnknownProduct(String::from("menus")))
    );
    assert_eq!(basket.quotes(), [quote(Product::Posters, 2)]);
}
