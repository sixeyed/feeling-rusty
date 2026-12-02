mod common;

use common::{lines, sample_chunks};
use l6_log_crunch::{stream_errors, ErrorHit};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

/// Reads until the channel closes. Panics instead of hanging if it never does.
fn drain(rx: Receiver<ErrorHit>) -> Vec<ErrorHit> {
    let mut hits = Vec::new();
    loop {
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(hit) => hits.push(hit),
            Err(RecvTimeoutError::Disconnected) => return hits,
            Err(RecvTimeoutError::Timeout) => {
                panic!("the channel never closed: is a Sender still alive somewhere?")
            }
        }
    }
}

#[test]
fn finds_every_server_error() {
    let mut found: Vec<(usize, String, u16)> = drain(stream_errors(sample_chunks()))
        .into_iter()
        .map(|hit| (hit.chunk, hit.entry.path, hit.entry.status))
        .collect();
    found.sort();
    assert_eq!(
        found,
        vec![
            (0, "/orders".to_string(), 500),
            (1, "/users".to_string(), 503),
            (2, "/orders".to_string(), 502),
        ]
    );
}

#[test]
fn hits_carry_the_whole_entry() {
    let hits = drain(stream_errors(vec![lines(&["PUT /users 503 2000"])]));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].chunk, 0);
    assert_eq!(hits[0].entry.method, "PUT");
    assert_eq!(hits[0].entry.millis, 2000);
}

#[test]
fn hits_from_one_chunk_arrive_in_line_order() {
    let chunk =
        |n: usize| -> Vec<String> { (0..200).map(|i| format!("GET /chunk{n} 500 {i}")).collect() };
    let hits = drain(stream_errors(vec![chunk(0), chunk(1), chunk(2)]));
    assert_eq!(hits.len(), 600);
    for n in 0..3 {
        let millis: Vec<u64> = hits
            .iter()
            .filter(|hit| hit.chunk == n)
            .map(|hit| hit.entry.millis)
            .collect();
        assert_eq!(millis, (0..200).collect::<Vec<u64>>());
    }
}

#[test]
fn channel_closes_when_there_are_no_errors() {
    let hits = drain(stream_errors(vec![
        lines(&["GET /health 200 1", "GET /missing 404 2"]),
        lines(&["garbage"]),
    ]));
    assert!(hits.is_empty());
}

#[test]
fn channel_closes_when_there_are_no_chunks() {
    assert!(drain(stream_errors(Vec::new())).is_empty());
}
