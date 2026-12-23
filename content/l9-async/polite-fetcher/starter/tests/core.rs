mod common;

use common::{body, broken, millis_since, within_an_hour, FakeServer};
use l9_polite_fetcher::{FetchError, Fetcher, Outcome};
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn returns_one_outcome_per_url() {
    let server = FakeServer::new();
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new().fetch_all(&["ok/10", "ok/20"], server.fetch()),
    )
    .await;
    assert_eq!(
        outcomes,
        vec![
            Outcome {
                url: "ok/10".to_string(),
                result: body("ok/10"),
            },
            Outcome {
                url: "ok/20".to_string(),
                result: body("ok/20"),
            },
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn outcomes_are_in_input_order_even_when_later_urls_finish_first() {
    let server = FakeServer::new();
    let urls = ["ok/300", "ok/100", "ok/200"];
    let outcomes =
        within_an_hour("fetch_all", Fetcher::new().fetch_all(&urls, server.fetch())).await;
    let order: Vec<&str> = outcomes.iter().map(|o| o.url.as_str()).collect();
    assert_eq!(order, urls);
    assert!(outcomes.iter().all(|o| o.result == body(&o.url)));
}

#[tokio::test(start_paused = true)]
async fn requests_overlap_instead_of_queueing() {
    let server = FakeServer::new();
    let start = Instant::now();
    within_an_hour(
        "fetch_all",
        Fetcher::new().fetch_all(&["ok/300", "ok/100", "ok/200"], server.fetch()),
    )
    .await;
    assert_eq!(
        server.max_in_flight(),
        3,
        "all three should be in flight at once"
    );
    assert_eq!(
        millis_since(start),
        300,
        "the batch should take as long as its slowest request"
    );
}

#[tokio::test(start_paused = true)]
async fn each_url_is_requested_exactly_once() {
    let server = FakeServer::new();
    within_an_hour(
        "fetch_all",
        Fetcher::new().fetch_all(&["ok/5#a", "ok/5#b", "fail/5"], server.fetch()),
    )
    .await;
    assert_eq!(server.calls("ok/5#a"), 1);
    assert_eq!(server.calls("ok/5#b"), 1);
    assert_eq!(server.calls("fail/5"), 1);
}

#[tokio::test(start_paused = true)]
async fn one_failure_does_not_spoil_the_rest() {
    let server = FakeServer::new();
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new().fetch_all(&["ok/50", "fail/10", "ok/20"], server.fetch()),
    )
    .await;
    assert_eq!(outcomes[0].result, body("ok/50"));
    assert_eq!(outcomes[1].result, broken("fail/10"));
    assert_eq!(outcomes[2].result, body("ok/20"));
}

#[tokio::test(start_paused = true)]
async fn no_urls_means_no_outcomes_and_no_requests() {
    let server = FakeServer::new();
    let outcomes = within_an_hour("fetch_all", Fetcher::new().fetch_all(&[], server.fetch())).await;
    assert!(outcomes.is_empty());
    assert_eq!(server.total_calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn accepts_a_plain_closure_returning_an_async_block() {
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new().fetch_all(&["shout", "nope"], |url: String| async move {
            if url == "nope" {
                Err(FetchError::Failed("no".to_string()))
            } else {
                Ok(url.to_uppercase())
            }
        }),
    )
    .await;
    assert_eq!(outcomes[0].result, Ok("SHOUT".to_string()));
    assert_eq!(
        outcomes[1].result,
        Err(FetchError::Failed("no".to_string()))
    );
}
