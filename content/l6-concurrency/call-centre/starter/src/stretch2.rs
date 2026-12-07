//! The end-of-shift report: every operator's quotes, and the minutes the
//! whole floor spent on each plan.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch2;`.

use std::cell::RefCell;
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

/// Each operator answers their own calls on a thread of their own, and adds
/// each call's minutes to the floor's tally as they go.
pub fn run_shift(prices: &Arc<PriceList>, operators: Vec<Vec<Call>>) -> ShiftReport {
    let floor = Arc::new(RefCell::new(Tally::new()));
    let handles: Vec<JoinHandle<Vec<Quote>>> = operators
        .into_iter()
        .map(|calls| {
            let prices = Arc::clone(prices);
            let floor = Arc::clone(&floor);
            thread::spawn(move || {
                let mut quotes = Vec::new();
                for call in &calls {
                    *floor.borrow_mut().entry(call.plan.clone()).or_insert(0) += call.minutes;
                    quotes.push(quote(&prices, call));
                }
                quotes
            })
        })
        .collect();

    let quotes = handles
        .into_iter()
        .map(|handle| handle.join().expect("an operator's thread panicked"))
        .collect();
    let minutes_by_plan = floor.borrow().clone();
    ShiftReport {
        quotes,
        minutes_by_plan,
    }
}
