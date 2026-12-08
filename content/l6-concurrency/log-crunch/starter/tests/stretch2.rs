mod common;

use common::{lines, sample_chunks, within_two_seconds};
use l6_log_crunch::{page_errors, stream_errors, ErrorHit};

const A_SENDER: &str = "is a Sender still alive somewhere?";

/// Streams the chunks' errors on a thread of its own and reads until the
/// channel closes, waiting up to two seconds for it to close.
fn all_hits(chunks: Vec<Vec<String>>) -> Vec<ErrorHit> {
    within_two_seconds("the error stream", A_SENDER, move || {
        stream_errors(chunks).iter().collect()
    })
}

/// The same, for the pager.
fn all_pages(chunks: Vec<Vec<String>>) -> Vec<ErrorHit> {
    within_two_seconds("the pager", A_SENDER, move || {
        page_errors(chunks).iter().collect()
    })
}

#[test]
fn finds_every_server_error() {
    let mut found: Vec<(usize, String, u16)> = all_hits(sample_chunks())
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
    let hits = all_hits(vec![lines(&["PUT /users 503 2000"])]);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].chunk, 0);
    assert_eq!(hits[0].entry.method, "PUT");
    assert_eq!(hits[0].entry.millis, 2000);
}

#[test]
fn hits_from_one_chunk_arrive_in_line_order() {
    let chunk =
        |n: usize| -> Vec<String> { (0..200).map(|i| format!("GET /chunk{n} 500 {i}")).collect() };
    let hits = all_hits(vec![chunk(0), chunk(1), chunk(2)]);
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
    let hits = all_hits(vec![
        lines(&["GET /health 200 1", "GET /missing 404 2"]),
        lines(&["garbage"]),
    ]);
    assert!(hits.is_empty());
}

#[test]
fn channel_closes_when_there_are_no_chunks() {
    assert!(all_hits(Vec::new()).is_empty());
}

#[test]
fn each_failing_path_is_paged_once() {
    let mut chunks = sample_chunks();
    chunks.push(lines(&["GET /users 504 3", "GET /users 500 4"]));
    let pages = all_pages(chunks);

    let mut paths: Vec<&str> = pages.iter().map(|hit| hit.entry.path.as_str()).collect();
    paths.sort();
    assert_eq!(
        paths,
        ["/orders", "/users"],
        "one page for each failing path"
    );
    for hit in &pages {
        let page = (hit.chunk, hit.entry.status);
        match hit.entry.path.as_str() {
            "/orders" => assert!(
                page == (0, 500) || page == (2, 502),
                "the page for /orders should be one of its errors, not {page:?}"
            ),
            _ => assert!(
                page == (1, 503) || page == (3, 504),
                "the page for /users should be the first error on it in chunk 1 or chunk 3, not {page:?}"
            ),
        }
    }

    assert!(all_pages(Vec::new()).is_empty());
    assert!(all_pages(vec![lines(&["GET /health 200 1"])]).is_empty());
}

#[test]
fn a_path_failing_in_every_chunk_is_paged_once() {
    let chunks: Vec<Vec<String>> = (0..8)
        .map(|_| (0..50).map(|i| format!("GET /busy 503 {i}")).collect())
        .collect();
    let pages = all_pages(chunks);
    assert_eq!(
        pages.len(),
        1,
        "eight chunks failing on /busy should page once, not {} times",
        pages.len()
    );
    assert_eq!(
        pages[0].entry.millis, 0,
        "the page should be the first error in the chunk it came from"
    );
}
