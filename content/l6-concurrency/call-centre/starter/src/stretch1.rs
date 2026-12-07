//! Operators who answer calls with the shift's script, and a shift that can
//! be worked by anything that answers calls.
//!
//! This file is not part of the crate until `lib.rs` says `pub mod stretch1;`.

use std::rc::Rc;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use crate::{quote, Call, PriceList};

/// Anything that can answer a call: an operator, a recorded message.
pub trait Answers {
    /// What the caller hears.
    fn answer(&self, call: &Call) -> String;
}

/// What every operator on the shift says first.
#[derive(Debug)]
struct Script {
    greeting: String,
}

/// What's on an operator's desk: the price list and the script, both shared
/// with every other operator on the shift.
#[derive(Debug)]
struct Desk {
    prices: Arc<PriceList>,
    script: Rc<Script>,
}

/// One operator, with their own name and a desk like everyone else's.
#[derive(Debug)]
pub struct Operator {
    name: String,
    desk: Desk,
}

impl Operator {
    /// The operator's name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl Answers for Operator {
    fn answer(&self, call: &Call) -> String {
        let opening = format!("{}, {} speaking.", self.desk.script.greeting, self.name);
        match quote(&self.desk.prices, call).pence {
            Some(pence) => format!(
                "{opening} {}: {} minutes on {} is {pence}p.",
                call.caller, call.minutes, call.plan
            ),
            None => format!("{opening} {}: we have no {} plan.", call.caller, call.plan),
        }
    }
}

/// An operator for each name, all sharing the one price list and the one
/// script.
pub fn staff(prices: &Arc<PriceList>, greeting: &str, names: &[&str]) -> Vec<Operator> {
    let script = Rc::new(Script {
        greeting: greeting.to_string(),
    });
    names
        .iter()
        .map(|name| Operator {
            name: name.to_string(),
            desk: Desk {
                prices: Arc::clone(prices),
                script: Rc::clone(&script),
            },
        })
        .collect()
}

/// Starts a thread on which `agent` answers `calls`, in order, and returns
/// at once. Joining the handle gives what each caller heard.
pub fn go_on_shift<A: Answers>(agent: A, calls: Vec<Call>) -> JoinHandle<Vec<String>> {
    thread::spawn(move || calls.iter().map(|call| agent.answer(call)).collect())
}
