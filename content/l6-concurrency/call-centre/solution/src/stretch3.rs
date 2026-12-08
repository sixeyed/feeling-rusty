//! Pricing the queues without taking them: each operator's thread borrows
//! their queue and the price list, and the prices point back at the calls.

use std::thread;

use crate::{Call, PriceList};

/// A call in the queue, and its price. The call is the caller's own, borrowed.
#[derive(Debug, PartialEq)]
pub struct Priced<'a> {
    pub call: &'a Call,
    pub pence: Option<u32>,
}

/// Prices every queue, one operator's thread per queue, in queue order. Every
/// thread borrows the price list and its queue, and finishes before this
/// function returns.
pub fn price_queues<'a>(prices: &PriceList, queues: &'a [Vec<Call>]) -> Vec<Vec<Priced<'a>>> {
    thread::scope(|scope| {
        let handles: Vec<_> = queues
            .iter()
            .map(|queue| {
                scope.spawn(move || {
                    queue
                        .iter()
                        .map(|call| Priced {
                            call,
                            pence: prices.rate(&call.plan).map(|rate| rate * call.minutes),
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("an operator's thread panicked"))
            .collect()
    })
}
