mod common;

use common::within_two_seconds;
use l6_toll_booth::stretch1::PriceBoard;
use l6_toll_booth::{PriceTable, TARIFF};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;

// Each test has a builder of its own, which counts how many times it has
// been called, so tests running at the same time can't add to each other's
// counts.

static FIRST_USE_BUILDS: AtomicUsize = AtomicUsize::new(0);

fn first_use_standard() -> PriceTable {
    FIRST_USE_BUILDS.fetch_add(1, Ordering::SeqCst);
    PriceTable::parse(TARIFF)
}

#[test]
fn the_table_is_built_on_first_use_not_before() {
    let board = PriceBoard::new(first_use_standard);
    assert_eq!(
        FIRST_USE_BUILDS.load(Ordering::SeqCst),
        0,
        "PriceBoard::new shouldn't build the table: nobody has asked for a price yet"
    );
    assert_eq!(board.price("car"), Some(250));
    assert_eq!(FIRST_USE_BUILDS.load(Ordering::SeqCst), 1);
}

static ONE_LANE_BUILDS: AtomicUsize = AtomicUsize::new(0);

fn one_lane_standard() -> PriceTable {
    ONE_LANE_BUILDS.fetch_add(1, Ordering::SeqCst);
    PriceTable::parse(TARIFF)
}

#[test]
fn many_prices_one_build() {
    let board = PriceBoard::new(one_lane_standard);
    for _ in 0..10 {
        assert_eq!(board.price("van"), Some(400));
        assert_eq!(board.price("lorry"), Some(900));
        assert_eq!(board.price("tractor"), None);
    }
    assert_eq!(
        ONE_LANE_BUILDS.load(Ordering::SeqCst),
        1,
        "the table should be built once, however many prices are asked for"
    );
}

static SAME_TABLE_BUILDS: AtomicUsize = AtomicUsize::new(0);

fn same_table_standard() -> PriceTable {
    SAME_TABLE_BUILDS.fetch_add(1, Ordering::SeqCst);
    PriceTable::parse(TARIFF)
}

#[test]
fn table_lends_out_the_same_table_every_time() {
    let board = PriceBoard::new(same_table_standard);
    let first: &PriceTable = board.table();
    let second: &PriceTable = board.table();
    assert!(
        std::ptr::eq(first, second),
        "table should lend out the board's one table, not a new one each time"
    );
    assert_eq!(first.price("motorbike"), Some(120));
    assert_eq!(SAME_TABLE_BUILDS.load(Ordering::SeqCst), 1);
}

fn standard() -> PriceTable {
    PriceTable::parse(TARIFF)
}

fn bank_holiday() -> PriceTable {
    PriceTable::parse("car 500\nvan 800")
}

#[test]
fn each_board_keeps_its_own_table() {
    let standard = PriceBoard::new(standard);
    let holiday = PriceBoard::new(bank_holiday);
    assert_eq!(standard.price("car"), Some(250));
    assert_eq!(holiday.price("car"), Some(500));
    assert_eq!(standard.price("car"), Some(250));
    assert_eq!(holiday.price("motorbike"), None);
}

static RUSH_HOUR_BUILDS: AtomicUsize = AtomicUsize::new(0);

fn rush_hour_standard() -> PriceTable {
    RUSH_HOUR_BUILDS.fetch_add(1, Ordering::SeqCst);
    PriceTable::parse(TARIFF)
}

#[test]
fn four_lanes_asking_at_once_build_it_once() {
    let prices = within_two_seconds("four lanes to read the price board", || {
        let board = Arc::new(PriceBoard::new(rush_hour_standard));
        let all_at_the_board = Arc::new(Barrier::new(4));
        let lanes: Vec<_> = (0..4)
            .map(|_| {
                let board = Arc::clone(&board);
                let all_at_the_board = Arc::clone(&all_at_the_board);
                thread::spawn(move || {
                    all_at_the_board.wait();
                    (0..10).map(|_| board.price("car")).collect::<Vec<_>>()
                })
            })
            .collect();
        lanes
            .into_iter()
            .flat_map(|lane| lane.join().expect("a lane's thread panicked"))
            .collect::<Vec<_>>()
    });
    assert_eq!(prices.len(), 40);
    assert!(prices.iter().all(|&price| price == Some(250)));
    assert_eq!(
        RUSH_HOUR_BUILDS.load(Ordering::SeqCst),
        1,
        "four lanes asked for prices at the same moment, and the table should still be built once"
    );
}
