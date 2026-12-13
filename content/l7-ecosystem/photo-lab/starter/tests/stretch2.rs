mod common;

use common::{batch, photo};
use l7_photo_lab::orders::{ink_by_order, packing_list};
use l7_photo_lab::{develop, develop_all, Print};
use std::collections::HashMap;

/// Each order's ink, worked out one print at a time.
fn by_hand(prints: &[Print]) -> HashMap<u32, u64> {
    let mut totals = HashMap::new();
    for print in prints {
        *totals.entry(print.order).or_insert(0) += print.ink();
    }
    totals
}

fn names(prints: &[Print]) -> Vec<&str> {
    prints.iter().map(|print| print.name.as_str()).collect()
}

#[test]
fn ink_by_order_adds_up_each_orders_prints() {
    let prints = vec![
        develop(&photo(4, "pier", 10, 10, 1)),
        develop(&photo(9, "dunes", 12, 8, 2)),
        develop(&photo(4, "lighthouse", 9, 11, 3)),
    ];
    let totals = ink_by_order(&prints);
    assert_eq!(totals.len(), 2, "two orders: {totals:?}");
    assert_eq!(totals[&4], prints[0].ink() + prints[2].ink(), "order 4");
    assert_eq!(totals[&9], prints[1].ink(), "order 9");
}

#[test]
fn ink_by_order_counts_every_print_in_a_big_batch() {
    let prints = develop_all(&batch(300));
    assert_eq!(ink_by_order(&prints), by_hand(&prints));
}

#[test]
fn ink_by_order_of_no_prints_is_empty() {
    assert!(ink_by_order(&[]).is_empty());
}

#[test]
fn packing_list_puts_the_orders_in_number_order() {
    let mut prints = develop_all(&batch(50));
    packing_list(&mut prints);
    let orders: Vec<u32> = prints.iter().map(|print| print.order).collect();
    let mut sorted = orders.clone();
    sorted.sort();
    assert_eq!(orders, sorted);
    assert_eq!(prints.len(), 50, "every print is still there");
}

#[test]
fn packing_list_keeps_each_orders_prints_in_the_order_they_were_in() {
    // batch gives the photos to orders 1 to 5 in turn: photo-0 to order 1,
    // photo-1 to order 2, and so on.
    let mut prints = develop_all(&batch(15));
    packing_list(&mut prints);
    assert_eq!(
        names(&prints),
        [
            "photo-0", "photo-5", "photo-10", // order 1
            "photo-1", "photo-6", "photo-11", // order 2
            "photo-2", "photo-7", "photo-12", // order 3
            "photo-3", "photo-8", "photo-13", // order 4
            "photo-4", "photo-9", "photo-14", // order 5
        ]
    );
}

#[test]
fn packing_list_keeps_a_long_run_of_one_order_as_it_was() {
    // 400 prints for one order between prints for two others.
    let mut prints = vec![develop(&photo(8, "last", 4, 4, 0))];
    for i in 0..400 {
        prints.push(develop(&photo(5, &format!("wedding-{i}"), 4, 4, i)));
    }
    prints.push(develop(&photo(2, "first", 4, 4, 1)));
    let wedding: Vec<String> = (0..400).map(|i| format!("wedding-{i}")).collect();

    packing_list(&mut prints);
    assert_eq!(prints[0].name, "first");
    assert_eq!(prints[401].name, "last");
    assert_eq!(
        names(&prints[1..401]),
        wedding,
        "the wedding's prints, in the order they came"
    );
}
