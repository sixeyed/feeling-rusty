//! The end-of-shift report: every operator's quotes, and the minutes the
//! whole floor spent on each plan.

use std::collections::HashMap;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use crate::{quote, Call, PriceList, Quote};

/// Minutes spent on each plan.
type Tally = HashMap<String, u32>;

/// What came out of a shift.
#[derive(Debug, PartialEq)]
pub struct ShiftReport {
    /// Each operator's quotes, in operator order.
    pub quotes: Vec<Vec<Quote>>,
    /// The minutes spent on each plan, across every operator. A plan nobody
    /// called about isn't in the map.
    pub minutes_by_plan: Tally,
}

/// Each operator answers their own calls on a thread of their own and keeps
/// a tally of their own; the tallies are added up once every thread is done.
pub fn run_shift(prices: &Arc<PriceList>, operators: Vec<Vec<Call>>) -> ShiftReport {
    let handles: Vec<JoinHandle<(Vec<Quote>, Tally)>> = operators
        .into_iter()
        .map(|calls| {
            let prices = Arc::clone(prices);
            thread::spawn(move || {
                let mut quotes = Vec::new();
                let mut tally = Tally::new();
                for call in &calls {
                    *tally.entry(call.plan.clone()).or_insert(0) += call.minutes;
                    quotes.push(quote(&prices, call));
                }
                (quotes, tally)
            })
        })
        .collect();

    let mut report = ShiftReport {
        quotes: Vec::new(),
        minutes_by_plan: Tally::new(),
    };
    for handle in handles {
        let (quotes, tally) = handle.join().expect("an operator's thread panicked");
        report.quotes.push(quotes);
        for (plan, minutes) in tally {
            *report.minutes_by_plan.entry(plan).or_insert(0) += minutes;
        }
    }
    report
}
