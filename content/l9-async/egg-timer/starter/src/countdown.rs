use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A future that counts down one tick each time it's polled: pending for
/// as many polls as it has ticks, then ready.
#[derive(Debug)]
pub struct Countdown {
    // Fields are yours to choose.
}

impl Countdown {
    /// A countdown that is pending for `ticks` polls before it's ready.
    pub fn new(ticks: u32) -> Countdown {
        todo!("make a countdown of {ticks} ticks")
    }

    /// The ticks still to go.
    pub fn remaining(&self) -> u32 {
        todo!("how many ticks are left?")
    }
}

impl Future for Countdown {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let _ = cx;
        todo!("tick once, and say whether the countdown is ready")
    }
}
