mod common;

use common::{body, millis_since, ms, within_an_hour, FakeServer};
use l9_polite_fetcher::{FetchError, Fetcher};
use tokio::sync::oneshot;
use tokio::time::{sleep, Instant};

#[tokio::test(start_paused = true)]
async fn a_shutdown_that_never_comes_changes_nothing() {
    let server = FakeServer::new();
    let outcomes = within_an_hour(
        "fetch_until",
        Fetcher::new().fetch_until(
            &["ok/300", "fail/100"],
            server.fetch(),
            std::future::pending::<()>(),
        ),
    )
    .await;
    assert_eq!(outcomes[0].result, body("ok/300"));
    assert!(matches!(outcomes[1].result, Err(FetchError::Failed(_))));
}

#[tokio::test(start_paused = true)]
async fn unfinished_requests_are_cancelled_at_shutdown() {
    let server = FakeServer::new();
    let start = Instant::now();
    let outcomes = within_an_hour(
        "fetch_until",
        Fetcher::new().fetch_until(
            &["ok/100", "ok/60000", "ok/200"],
            server.fetch(),
            sleep(ms(500)),
        ),
    )
    .await;
    assert_eq!(outcomes[0].result, body("ok/100"));
    assert_eq!(outcomes[1].result, Err(FetchError::Cancelled));
    assert_eq!(outcomes[2].result, body("ok/200"));
    assert_eq!(
        millis_since(start),
        500,
        "should return as soon as shutdown fires"
    );
}

#[tokio::test(start_paused = true)]
async fn cancelled_requests_really_stop() {
    let server = FakeServer::new();
    within_an_hour(
        "fetch_until",
        Fetcher::new().fetch_until(&["ok/100", "ok/60000"], server.fetch(), sleep(ms(500))),
    )
    .await;
    assert_eq!(
        server.in_flight(),
        0,
        "the slow request should have been dropped"
    );

    // Give anything left running in the background plenty of time to finish.
    sleep(ms(120_000)).await;
    assert_eq!(server.completed(), 1);
}

#[tokio::test(start_paused = true)]
async fn requests_still_waiting_for_a_slot_are_cancelled_unsent() {
    let server = FakeServer::new();
    let outcomes = within_an_hour(
        "fetch_until",
        Fetcher::new().max_concurrent(1).fetch_until(
            &["ok/300#a", "ok/300#b", "ok/300#c"],
            server.fetch(),
            sleep(ms(400)),
        ),
    )
    .await;
    assert_eq!(outcomes[0].result, body("ok/300#a"));
    assert_eq!(outcomes[1].result, Err(FetchError::Cancelled));
    assert_eq!(outcomes[2].result, Err(FetchError::Cancelled));

    sleep(ms(10_000)).await;
    assert_eq!(
        server.calls("ok/300#c"),
        0,
        "the third request should never be sent"
    );
}

#[tokio::test(start_paused = true)]
async fn a_request_that_is_backing_off_is_cancelled_too() {
    let server = FakeServer::new();
    let outcomes = within_an_hour(
        "fetch_until",
        Fetcher::new().retries(10, ms(1000)).fetch_until(
            &["fail/0"],
            server.fetch(),
            sleep(ms(2500)),
        ),
    )
    .await;
    assert_eq!(outcomes[0].result, Err(FetchError::Cancelled));

    sleep(ms(60_000)).await;
    assert_eq!(
        server.calls("fail/0"),
        2,
        "attempts at 0s and 1s; the retry due at 3s should never happen"
    );
}

#[tokio::test(start_paused = true)]
async fn shutdown_can_be_any_future_such_as_a_oneshot_channel() {
    let server = FakeServer::new();
    let (stop, stopped) = oneshot::channel::<()>();
    tokio::spawn(async move {
        sleep(ms(150)).await;
        let _ = stop.send(());
    });

    let shutdown = async move {
        let _ = stopped.await;
    };
    let outcomes = within_an_hour(
        "fetch_until",
        Fetcher::new().fetch_until(&["ok/100", "ok/200"], server.fetch(), shutdown),
    )
    .await;
    assert_eq!(outcomes[0].result, body("ok/100"));
    assert_eq!(outcomes[1].result, Err(FetchError::Cancelled));
}

#[tokio::test(start_paused = true)]
async fn fetch_all_still_works_alongside_fetch_until() {
    let server = FakeServer::new();
    let outcomes = within_an_hour(
        "fetch_all",
        Fetcher::new()
            .max_concurrent(2)
            .fetch_all(&["ok/100", "ok/200", "ok/300"], server.fetch()),
    )
    .await;
    assert!(outcomes.iter().all(|o| o.result == body(&o.url)));
}
