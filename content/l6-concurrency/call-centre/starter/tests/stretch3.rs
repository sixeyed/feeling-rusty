use std::ptr;

use l6_call_centre::stretch3::{price_queues, Priced};
use l6_call_centre::{Call, PriceList};

fn queues() -> Vec<Vec<Call>> {
    vec![
        vec![
            Call::new("Ada", "Evening", 12),
            Call::new("Bo", "Daytime", 2),
        ],
        vec![],
        vec![Call::new("Cy", "Platinum", 4)],
    ]
}

#[test]
fn every_queue_is_priced_in_order() {
    let prices = PriceList::new(&[("Daytime", 12), ("Evening", 5)]);
    let queues = queues();
    let priced = price_queues(&prices, &queues);
    let pence: Vec<Vec<Option<u32>>> = priced
        .iter()
        .map(|queue| queue.iter().map(|p| p.pence).collect())
        .collect();
    assert_eq!(pence, [vec![Some(60), Some(24)], vec![], vec![None]]);
}

#[test]
fn each_price_points_at_the_caller_s_own_call() {
    let prices = PriceList::new(&[("Daytime", 12), ("Evening", 5)]);
    let queues = queues();
    let priced = price_queues(&prices, &queues);
    assert!(ptr::eq(priced[0][0].call, &queues[0][0]));
    assert!(ptr::eq(priced[0][1].call, &queues[0][1]));
    assert!(ptr::eq(priced[2][0].call, &queues[2][0]));
    assert_eq!(
        priced[2][0],
        Priced {
            call: &queues[2][0],
            pence: None
        }
    );
}

#[test]
fn the_price_list_and_the_queues_are_only_borrowed() {
    let prices = PriceList::new(&[("Weekend", 3)]);
    let queues = vec![vec![Call::new("Di", "Weekend", 20)]];
    let first = price_queues(&prices, &queues);
    let second = price_queues(&prices, &queues);
    assert_eq!(first, second);
    assert_eq!(first[0][0].pence, Some(60));
    assert_eq!(prices.rate("Weekend"), Some(3));
    assert_eq!(queues[0][0].caller, "Di");
}

#[test]
fn no_queues_means_nothing_to_price() {
    let prices = PriceList::new(&[]);
    assert!(price_queues(&prices, &[]).is_empty());
}
