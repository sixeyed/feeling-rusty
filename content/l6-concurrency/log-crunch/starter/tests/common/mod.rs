#![allow(dead_code)]

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// Turns string literals into the owned lines the API takes.
pub fn lines(raw: &[&str]) -> Vec<String> {
    raw.iter().map(|line| line.to_string()).collect()
}

/// Three chunks of a small access log, including two lines that don't parse.
pub fn sample_chunks() -> Vec<Vec<String>> {
    vec![
        lines(&[
            "GET /orders 200 35",
            "POST /orders 201 120",
            "GET /health 200 1",
            "GET /orders 500 900",
        ]),
        lines(&[
            "GET /users 200 20",
            "this line is rubbish",
            "GET /users 404 4",
            "PUT /users 503 2000",
            "GET /health 200 1",
        ]),
        lines(&[
            "DELETE /orders 204 60",
            "GET /orders 502 1500",
            "GET /orders two-hundred 10",
        ]),
    ]
}

/// Runs `work` on a thread of its own and waits up to two seconds for its
/// answer, so a test that would wait for ever fails quickly instead.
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
            panic!("the thread running {waiting_for} panicked before answering")
        }
    }
}
