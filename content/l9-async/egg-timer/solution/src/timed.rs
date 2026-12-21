use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A future that runs another and counts how many times it was polled.
pub struct Timed<F> {
    inner: F,
    polls: u32,
}

impl<F: Future + Unpin> Timed<F> {
    /// Wraps `inner`, which must be `Unpin`: pin it first if it isn't.
    pub fn new(inner: F) -> Timed<F> {
        Timed { inner, polls: 0 }
    }
}

/// Wraps any future, by pinning it in a box first.
pub fn timed<F: Future>(future: F) -> Timed<Pin<Box<F>>> {
    Timed::new(Box::pin(future))
}

impl<F: Future + Unpin> Future for Timed<F> {
    type Output = (F::Output, u32);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.polls += 1;
        let polls = self.polls;
        Pin::new(&mut self.inner)
            .poll(cx)
            .map(|output| (output, polls))
    }
}
