mod common;

use common::{body, broken, millis_since, ms, within_an_hour, FakeServer};
use l9_polite_fetcher::{FetchError, Fetcher};
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn a_slow_request_times_out() {
    let server = FakeServer::new();
    let start = Instant::now();
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new()
            .timeout(ms(1000))
            .fetch_all(&["ok/5000", "ok/200"], server.fetch()),
    )
    .await;
    assert_eq!(outcomes[0].result, Err(FetchError::Timeout));
    assert_eq!(outcomes[1].result, body("ok/200"));
    assert_eq!(
        millis_since(start),
        1000,
        "nobody should wait for the slow one"
    );
    assert_eq!(
        server.in_flight(),
        0,
        "the timed-out request should be dropped"
    );
}

#[tokio::test(start_paused = true)]
async fn nothing_is_retried_unless_asked() {
    let server = FakeServer::new();
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new().fetch_all(&["fail/10"], server.fetch()),
    )
    .await;
    assert_eq!(outcomes[0].result, broken("fail/10"));
    assert_eq!(server.calls("fail/10"), 1);
}

#[tokio::test(start_paused = true)]
async fn retries_until_the_request_succeeds() {
    let server = FakeServer::new();
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new()
            .retries(5, ms(100))
            .fetch_all(&["flaky/2/0", "ok/0"], server.fetch()),
    )
    .await;
    assert_eq!(outcomes[0].result, body("flaky/2/0"));
    assert_eq!(
        server.calls("flaky/2/0"),
        3,
        "two failures, then the one that worked"
    );
    assert_eq!(server.calls("ok/0"), 1, "a success is never retried");
}

#[tokio::test(start_paused = true)]
async fn backoff_doubles_after_every_failure() {
    let server = FakeServer::new();
    let start = Instant::now();
    within_an_hour(
        "fetch_all",
        Fetcher::new()
            .retries(5, ms(100))
            .fetch_all(&["flaky/3/0"], server.fetch()),
    )
    .await;
    assert_eq!(millis_since(start), 100 + 200 + 400);
}

#[tokio::test(start_paused = true)]
async fn gives_up_when_the_retries_run_out() {
    let server = FakeServer::new();
    let start = Instant::now();
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new()
            .retries(2, ms(100))
            .fetch_all(&["fail/0"], server.fetch()),
    )
    .await;
    assert_eq!(
        outcomes[0].result,
        broken("fail/0"),
        "the last error is the one reported"
    );
    assert_eq!(
        server.calls("fail/0"),
        3,
        "one first attempt plus two retries"
    );
    assert_eq!(
        millis_since(start),
        100 + 200,
        "no sleep after the final attempt"
    );
}

#[tokio::test(start_paused = true)]
async fn a_timeout_counts_as_a_failure_and_is_retried() {
    let server = FakeServer::new();
    let start = Instant::now();
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new()
            .timeout(ms(1000))
            .retries(1, ms(500))
            .fetch_all(&["ok/5000"], server.fetch()),
    )
    .await;
    assert_eq!(outcomes[0].result, Err(FetchError::Timeout));
    assert_eq!(server.calls("ok/5000"), 2);
    assert_eq!(millis_since(start), 1000 + 500 + 1000);
}

#[tokio::test(start_paused = true)]
async fn a_request_that_is_backing_off_does_not_hold_a_slot() {
    // One slot. The flaky URL fails at once and backs off for 100ms; the
    // other URL should use the slot during that pause.
    let server = FakeServer::new();
    let start = Instant::now();
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new()
            .max_concurrent(1)
            .retries(1, ms(100))
            .fetch_all(&["flaky/1/0", "ok/50"], server.fetch()),
    )
    .await;
    assert_eq!(outcomes[0].result, body("flaky/1/0"));
    assert_eq!(outcomes[1].result, body("ok/50"));
    assert_eq!(server.max_in_flight(), 1);
    assert_eq!(millis_since(start), 100);
}
