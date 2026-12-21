use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A future that counts down one tick each time it's polled: pending for
/// as many polls as it has ticks, then ready.
#[derive(Debug)]
pub struct Countdown {
    remaining: u32,
}

impl Countdown {
    /// A countdown that is pending for `ticks` polls before it's ready.
    pub fn new(ticks: u32) -> Countdown {
        Countdown { remaining: ticks }
    }

    /// The ticks still to go.
    pub fn remaining(&self) -> u32 {
        self.remaining
    }
}

impl Future for Countdown {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.remaining == 0 {
            return Poll::Ready(());
        }
        self.remaining -= 1;
        // Nothing else will wake this task, so it asks to be polled again
        // before it says it isn't ready.
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}
