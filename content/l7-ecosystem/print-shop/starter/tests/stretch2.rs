mod behaviour;

use l7_print_shop::orders::basket::Basket;
use l7_print_shop::orders::line::{parse_line, Job};
use l7_print_shop::orders::OrderError;
use l7_print_shop::Product;

#[test]
fn job_new_makes_a_job_the_press_can_run() {
    let job = Job::new(Product::Posters, 3).unwrap();
    assert_eq!(job.product(), Product::Posters);
    assert_eq!(job.copies(), 3);
    assert_eq!(Job::new(Product::Flyers, 1).unwrap().copies(), 1);
    assert_eq!(Job::new(Product::Flyers, 5000).unwrap().copies(), 5000);
}

#[test]
fn job_new_turns_down_a_job_with_no_copies() {
    assert_eq!(
        Job::new(Product::BusinessCards, 0),
        Err(OrderError::NoCopies)
    );
}

#[test]
fn job_new_turns_down_more_than_the_press_can_run() {
    assert_eq!(
        Job::new(Product::Flyers, 5001),
        Err(OrderError::TooMany(5001))
    );
}

#[test]
fn parse_line_makes_the_same_job_as_job_new() {
    assert_eq!(parse_line("3 posters"), Job::new(Product::Posters, 3));
    assert_eq!(parse_line("0 flyers"), Err(OrderError::NoCopies));
    assert_eq!(parse_line("9000 flyers"), Err(OrderError::TooMany(9000)));
}

#[test]
fn a_job_from_job_new_goes_in_a_basket() {
    let mut basket = Basket::new();
    basket.add(Job::new(Product::Posters, 2).unwrap());
    assert_eq!(basket.total_pence(), 800 + 495);
}
