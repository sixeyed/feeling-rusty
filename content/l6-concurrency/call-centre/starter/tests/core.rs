use std::sync::Arc;

use l6_call_centre::{answer_calls, desks, quote, Call, PriceList, Quote};

fn price_list() -> PriceList {
    PriceList::new(&[("Daytime", 12), ("Evening", 5), ("Weekend", 3)])
}

fn priced(caller: &str, pence: u32) -> Quote {
    Quote {
        caller: caller.to_string(),
        pence: Some(pence),
    }
}

#[test]
fn a_quote_is_the_rate_times_the_minutes() {
    let prices = price_list();
    assert_eq!(
        quote(&prices, &Call::new("Ada", "Evening", 12)),
        priced("Ada", 60)
    );
    assert_eq!(
        quote(&prices, &Call::new("Bo", "Daytime", 1)),
        priced("Bo", 12)
    );
}

#[test]
fn a_plan_that_isn_t_on_the_list_has_no_price() {
    let prices = price_list();
    let quoted = quote(&prices, &Call::new("Cy", "Platinum", 10));
    assert_eq!(quoted.caller, "Cy");
    assert_eq!(quoted.pence, None);
}

#[test]
fn every_desk_shares_the_one_price_list() {
    let prices = Arc::new(price_list());
    let handed_out = desks(&prices, 3);
    assert_eq!(handed_out.len(), 3);
    for desk in &handed_out {
        assert!(Arc::ptr_eq(desk, &prices), "a desk has a copy of its own");
    }
    assert_eq!(Arc::strong_count(&prices), 4);
    drop(handed_out);
    assert_eq!(Arc::strong_count(&prices), 1);
}

#[test]
fn each_operator_answers_their_own_calls_in_order() {
    let prices = Arc::new(price_list());
    let operators = vec![
        vec![
            Call::new("Ada", "Evening", 12),
            Call::new("Bo", "Daytime", 1),
        ],
        vec![Call::new("Cy", "Weekend", 20)],
        vec![
            Call::new("Di", "Platinum", 5),
            Call::new("Ed", "Daytime", 10),
        ],
    ];
    let quotes = answer_calls(&prices, operators);
    assert_eq!(
        quotes,
        vec![
            vec![priced("Ada", 60), priced("Bo", 12)],
            vec![priced("Cy", 60)],
            vec![
                Quote {
                    caller: "Di".to_string(),
                    pence: None
                },
                priced("Ed", 120)
            ],
        ]
    );
}

#[test]
fn the_caller_still_has_the_price_list_afterwards() {
    let prices = Arc::new(price_list());
    answer_calls(&prices, vec![vec![Call::new("Ada", "Evening", 12)], vec![]]);
    assert_eq!(Arc::strong_count(&prices), 1);
    assert_eq!(prices.rate("Weekend"), Some(3));
}

#[test]
fn no_operators_means_no_quotes() {
    let prices = Arc::new(price_list());
    assert!(answer_calls(&prices, Vec::new()).is_empty());
}
