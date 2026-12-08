//! Call centre: operators answering calls, each on a thread of their own,
//! all quoting from the one price list.
//!
//! A price list says how many pence a minute each plan costs. A call says who
//! is calling, on which plan, for how many minutes, and a quote is that call's
//! price, or no price if there's no such plan.
//!
//! The code is right, except that it shares the price list in a way that
//! can't cross from one thread to another.

use std::collections::HashMap;
use std::rc::Rc;
use std::thread::{self, JoinHandle};

/// What each plan costs, in pence a minute. It's built once and only read
/// after that, so the operators can share it.
#[derive(Debug)]
pub struct PriceList {
    rates: HashMap<String, u32>,
}

impl PriceList {
    /// A price list from `(plan, pence a minute)` pairs.
    pub fn new(rates: &[(&str, u32)]) -> PriceList {
        PriceList {
            rates: rates
                .iter()
                .map(|&(plan, pence)| (plan.to_string(), pence))
                .collect(),
        }
    }

    /// The plan's rate in pence a minute, or `None` if there's no such plan.
    pub fn rate(&self, plan: &str) -> Option<u32> {
        self.rates.get(plan).copied()
    }
}

/// One call: who is calling, on which plan, and for how many minutes.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub caller: String,
    pub plan: String,
    pub minutes: u32,
}

impl Call {
    pub fn new(caller: &str, plan: &str, minutes: u32) -> Call {
        Call {
            caller: caller.to_string(),
            plan: plan.to_string(),
            minutes,
        }
    }
}

/// What a call costs: `None` if the caller's plan isn't on the price list.
#[derive(Debug, Clone, PartialEq)]
pub struct Quote {
    pub caller: String,
    pub pence: Option<u32>,
}

/// Prices one call from the price list.
pub fn quote(prices: &PriceList, call: &Call) -> Quote {
    Quote {
        caller: call.caller.clone(),
        pence: prices.rate(&call.plan).map(|rate| rate * call.minutes),
    }
}

/// A handle to the price list for each of `operators` desks: the same list,
/// shared, not a copy.
pub fn desks(prices: &Rc<PriceList>, operators: usize) -> Vec<Rc<PriceList>> {
    (0..operators).map(|_| Rc::clone(prices)).collect()
}

/// Each operator answers their own calls, in order, on a thread of their own,
/// quoting from the shared price list. The quotes come back in operator order.
pub fn answer_calls(prices: &Rc<PriceList>, operators: Vec<Vec<Call>>) -> Vec<Vec<Quote>> {
    let handles: Vec<JoinHandle<Vec<Quote>>> = desks(prices, operators.len())
        .into_iter()
        .zip(operators)
        .map(|(desk, calls)| {
            thread::spawn(move || calls.iter().map(|call| quote(&desk, call)).collect())
        })
        .collect();
    handles
        .into_iter()
        .map(|handle| handle.join().expect("an operator's thread panicked"))
        .collect()
}
