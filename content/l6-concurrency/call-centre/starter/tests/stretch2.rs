use std::collections::HashMap;
use std::sync::Arc;

use l6_call_centre::stretch2::{run_shift, ShiftReport};
use l6_call_centre::{Call, PriceList, Quote};

fn prices() -> Arc<PriceList> {
    Arc::new(PriceList::new(&[("Daytime", 12), ("Evening", 5)]))
}

fn minutes(pairs: &[(&str, u32)]) -> HashMap<String, u32> {
    pairs
        .iter()
        .map(|&(plan, minutes)| (plan.to_string(), minutes))
        .collect()
}

#[test]
fn the_report_has_each_operator_s_quotes_in_order() {
    let report = run_shift(
        &prices(),
        vec![
            vec![
                Call::new("Ada", "Evening", 12),
                Call::new("Bo", "Daytime", 2),
            ],
            vec![Call::new("Cy", "Daytime", 10)],
        ],
    );
    let callers: Vec<Vec<&str>> = report
        .quotes
        .iter()
        .map(|quotes| quotes.iter().map(|q| q.caller.as_str()).collect())
        .collect();
    assert_eq!(callers, [vec!["Ada", "Bo"], vec!["Cy"]]);
    assert_eq!(
        report.quotes[1],
        [Quote {
            caller: "Cy".to_string(),
            pence: Some(120)
        }]
    );
}

#[test]
fn one_operator_s_minutes_are_added_up_by_plan() {
    let report = run_shift(
        &prices(),
        vec![vec![
            Call::new("Ada", "Evening", 12),
            Call::new("Bo", "Daytime", 2),
            Call::new("Cy", "Evening", 8),
        ]],
    );
    assert_eq!(
        report.minutes_by_plan,
        minutes(&[("Evening", 20), ("Daytime", 2)])
    );
}

#[test]
fn the_floor_s_minutes_are_added_up_across_every_operator() {
    let report = run_shift(
        &prices(),
        vec![
            vec![
                Call::new("Ada", "Evening", 12),
                Call::new("Bo", "Daytime", 2),
            ],
            vec![Call::new("Cy", "Daytime", 10)],
            vec![Call::new("Di", "Evening", 3), Call::new("Ed", "Evening", 1)],
        ],
    );
    assert_eq!(
        report.minutes_by_plan,
        minutes(&[("Evening", 16), ("Daytime", 12)])
    );
}

#[test]
fn a_call_on_a_plan_that_isn_t_listed_still_counts_its_minutes() {
    let report = run_shift(
        &prices(),
        vec![vec![Call::new("Fay", "Platinum", 7)], vec![]],
    );
    assert_eq!(report.quotes[0][0].pence, None);
    assert!(report.quotes[1].is_empty());
    assert_eq!(report.minutes_by_plan, minutes(&[("Platinum", 7)]));
}

#[test]
fn an_empty_shift_has_an_empty_report() {
    let prices = prices();
    let report = run_shift(&prices, Vec::new());
    assert_eq!(
        report,
        ShiftReport {
            quotes: Vec::new(),
            minutes_by_plan: HashMap::new(),
        }
    );
    assert_eq!(Arc::strong_count(&prices), 1);
}
