mod common;

use common::within_two_seconds;
use l6_toll_booth::stretch2::{standard_prices, STANDARD_PRICES};
use l6_toll_booth::{PriceTable, TARIFF};
use std::sync::{Arc, Barrier, LazyLock};
use std::thread;

#[test]
fn the_standard_prices_are_the_tariffs() {
    let prices: &'static PriceTable = standard_prices();
    assert_eq!(*prices, PriceTable::parse(TARIFF));
    assert_eq!(prices.price("lorry"), Some(900));
}

#[test]
fn the_static_derefs_to_the_table() {
    let lazy: &LazyLock<PriceTable> = &STANDARD_PRICES;
    assert_eq!(lazy.price("car"), Some(250));
    assert_eq!(**lazy, PriceTable::parse(TARIFF));
}

#[test]
fn standard_prices_lends_out_the_static_every_time() {
    let first = standard_prices();
    let second = standard_prices();
    assert!(
        std::ptr::eq(first, second),
        "standard_prices should lend out one table, not a new one each call"
    );
    assert!(
        std::ptr::eq(first, &*STANDARD_PRICES),
        "standard_prices should lend out the table in STANDARD_PRICES"
    );
}

#[test]
fn every_lane_reads_the_one_table() {
    let tables = within_two_seconds("four lanes to read the standard prices", || {
        let all_at_the_board = Arc::new(Barrier::new(4));
        let lanes: Vec<_> = (0..4)
            .map(|_| {
                let all_at_the_board = Arc::clone(&all_at_the_board);
                thread::spawn(move || {
                    all_at_the_board.wait();
                    standard_prices()
                })
            })
            .collect();
        lanes
            .into_iter()
            .map(|lane| lane.join().expect("a lane's thread panicked"))
            .collect::<Vec<_>>()
    });
    let here = standard_prices();
    assert!(
        tables.iter().all(|&table| std::ptr::eq(table, here)),
        "every lane should read the same table, wherever it is asked from"
    );
}
