mod common;

use common::{body, millis_since, ms, within_an_hour, FakeServer};
use l9_polite_fetcher::Fetcher;
use tokio::time::{timeout, Instant};

const SIX: [&str; 6] = [
    "ok/100#a", "ok/100#b", "ok/100#c", "ok/100#d", "ok/100#e", "ok/100#f",
];

#[tokio::test(start_paused = true)]
async fn never_more_than_the_limit_in_flight() {
    let server = FakeServer::new();
    within_an_hour(
        "fetch_all",
        Fetcher::new()
            .max_concurrent(2)
            .fetch_all(&SIX, server.fetch()),
    )
    .await;
    assert_eq!(server.max_in_flight(), 2);
    assert_eq!(server.total_calls(), 6);
}

#[tokio::test(start_paused = true)]
async fn six_requests_two_at_a_time_take_three_rounds() {
    let server = FakeServer::new();
    let start = Instant::now();
    within_an_hour(
        "fetch_all",
        Fetcher::new()
            .max_concurrent(2)
            .fetch_all(&SIX, server.fetch()),
    )
    .await;
    assert_eq!(millis_since(start), 300);
}

#[tokio::test(start_paused = true)]
async fn a_free_slot_is_reused_straight_away() {
    // One slow request should hold up one slot, not the whole batch:
    // slot 1 runs 100 + 100 + 100, slot 2 runs the 300.
    let server = FakeServer::new();
    let start = Instant::now();
    within_an_hour(
        "fetch_all",
        Fetcher::new().max_concurrent(2).fetch_all(
            &["ok/100#a", "ok/300", "ok/100#b", "ok/100#c"],
            server.fetch(),
        ),
    )
    .await;
    assert_eq!(millis_since(start), 300);
}

#[tokio::test(start_paused = true)]
async fn outcomes_stay_in_input_order_under_a_limit() {
    let server = FakeServer::new();
    let urls = ["ok/300", "ok/10", "ok/200", "ok/20"];
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new()
            .max_concurrent(2)
            .fetch_all(&urls, server.fetch()),
    )
    .await;
    let order: Vec<&str> = outcomes.iter().map(|o| o.url.as_str()).collect();
    assert_eq!(order, urls);
    assert!(outcomes.iter().all(|o| o.result == body(&o.url)));
}

#[tokio::test(start_paused = true)]
async fn a_limit_of_one_is_one_at_a_time() {
    let server = FakeServer::new();
    let start = Instant::now();
    within_an_hour(
        "fetch_all",
        Fetcher::new()
            .max_concurrent(1)
            .fetch_all(&["ok/100", "ok/200", "ok/300"], server.fetch()),
    )
    .await;
    assert_eq!(server.max_in_flight(), 1);
    assert_eq!(millis_since(start), 600);
}

#[tokio::test(start_paused = true)]
async fn a_limit_of_zero_is_treated_as_one() {
    let server = FakeServer::new();
    let fetcher = Fetcher::new().max_concurrent(0);
    let batch = fetcher.fetch_all(&["ok/100#a", "ok/100#b"], server.fetch());
    // On a paused clock this fires only if the fetcher is stuck forever.
    let outcomes = timeout(ms(3_600_000), batch)
        .await
        .expect("the fetcher never finished: are there zero slots to wait for?");
    assert_eq!(outcomes.len(), 2);
    assert_eq!(server.max_in_flight(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_generous_limit_changes_nothing() {
    let server = FakeServer::new();
    let start = Instant::now();
    within_an_hour(
        "fetch_all",
        Fetcher::new()
            .max_concurrent(100)
            .fetch_all(&SIX, server.fetch()),
    )
    .await;
    assert_eq!(server.max_in_flight(), 6);
    assert_eq!(millis_since(start), 100);
}
