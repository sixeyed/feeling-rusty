#![allow(dead_code)]

//! Helpers for the tests: a waker that counts its wake-ups, and limits on
//! how long a test waits for something that might never happen.

use std::future::Future;
use std::pin::Pin;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

/// Counts how many times its wakers are woken. `counter.waker()` makes a
/// waker for it, and every clone of that waker counts to the same counter.
#[derive(Default)]
pub struct WakeCounter {
    wakes: Mutex<usize>,
    woken: Condvar,
}

impl WakeCounter {
    pub fn new() -> Arc<WakeCounter> {
        Arc::new(WakeCounter::default())
    }

    pub fn waker(self: &Arc<Self>) -> Waker {
        Waker::from(Arc::clone(self))
    }

    /// How many times it has been woken so far.
    pub fn wakes(&self) -> usize {
        *self.wakes.lock().unwrap()
    }

    /// Waits, for five seconds at most, until it has been woken `wakes`
    /// times, and fails the test if it hasn't.
    #[track_caller]
    pub fn wait_for_wakes(&self, wakes: usize, waiting_for: &str) {
        let count = self.wakes.lock().unwrap();
        let (count, _) = self
            .woken
            .wait_timeout_while(count, Duration::from_secs(5), |count| *count < wakes)
            .unwrap();
        assert!(
            *count >= wakes,
            "still waiting after 5 seconds for {waiting_for}: the waker was woken {} time(s), not {wakes}",
            *count
        );
    }
}

impl Wake for WakeCounter {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        *self.wakes.lock().unwrap() += 1;
        self.woken.notify_all();
    }
}

/// Polls `future` once, with `waker` in the context, as a runtime would.
pub fn poll_once<F: Future + Unpin>(future: &mut F, waker: &Waker) -> Poll<F::Output> {
    let mut cx = Context::from_waker(waker);
    Pin::new(future).poll(&mut cx)
}

/// Runs `work` on a thread of its own and waits five seconds at most for
/// its answer, so code that would wait for ever fails the test instead.
#[track_caller]
pub fn within_five_seconds<T: Send + 'static>(
    waiting_for: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(work());
    });
    match receiver.recv_timeout(Duration::from_secs(5)) {
        Ok(answer) => answer,
        Err(RecvTimeoutError::Timeout) => {
            panic!("still waiting after 5 seconds for {waiting_for}")
        }
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the thread running {waiting_for} panicked before it finished")
        }
    }
}

/// Awaits `future` under tokio, and fails the test if it hasn't finished
/// within an hour on the paused clock, which is no time at all in real time.
pub async fn within_an_hour<F: Future>(waiting_for: &str, future: F) -> F::Output {
    match tokio::time::timeout(Duration::from_secs(3600), future).await {
        Ok(output) => output,
        Err(_) => panic!("still waiting after an hour for {waiting_for}"),
    }
}

/// Awaits `future` under tokio with the clock running, and fails the test
/// if it hasn't finished within five real seconds.
pub async fn within_five_real_seconds<F: Future>(waiting_for: &str, future: F) -> F::Output {
    match tokio::time::timeout(Duration::from_secs(5), future).await {
        Ok(output) => output,
        Err(_) => panic!("still waiting after 5 seconds for {waiting_for}"),
    }
}

/// `n` milliseconds.
pub fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}
