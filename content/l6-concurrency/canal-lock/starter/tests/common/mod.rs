use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// Runs `work` on a thread of its own and waits up to two seconds for its
/// answer, so a test that would wait for ever fails quickly instead. If time
/// runs out, the test fails with `waiting_for` and `question`; if `work`
/// panics, it fails at once.
pub fn within_two_seconds<T: Send + 'static>(
    waiting_for: &str,
    question: &str,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(work());
    });
    match receiver.recv_timeout(Duration::from_secs(2)) {
        Ok(answer) => answer,
        Err(RecvTimeoutError::Timeout) => {
            panic!("still waiting after 2 seconds for {waiting_for}: {question}")
        }
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the thread waiting for {waiting_for} panicked before answering")
        }
    }
}
