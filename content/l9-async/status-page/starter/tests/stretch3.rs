mod common;

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use axum::routing::get;
use axum::Router;
use common::{eventually, http, ms, secs, within_two_seconds, Fakes};
use l9_status_page::{client, router, run, Board, Checker};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;
use tokio::task::JoinHandle;
use tokio::time::sleep;
use tokio_util::sync::CancellationToken;

/// A port of its own on 127.0.0.1 for the status page, and its address.
async fn listener() -> (TcpListener, SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("can bind a port on 127.0.0.1");
    let address = listener
        .local_addr()
        .expect("a bound listener has an address");
    (listener, address)
}

/// A stand-in for the checker's task, which ends as soon as `shutdown` is
/// cancelled.
fn idle_checker(shutdown: &CancellationToken) -> JoinHandle<()> {
    let shutdown = shutdown.clone();
    tokio::spawn(async move { shutdown.cancelled().await })
}

#[tokio::test]
async fn the_checker_stops_when_its_token_is_cancelled() {
    let fakes = Fakes::start().await;
    let endpoints = vec![fakes.endpoint("shop", "/up/2.4.1")];
    let board = Board::new(&endpoints);
    let stop = CancellationToken::new();

    let checker = Checker::new(client(secs(2)), endpoints)
        .every(ms(20))
        .stop_on(stop.clone())
        .spawn(board);
    eventually("the checker to check twice", || {
        fakes.hits("/up/2.4.1") >= 2
    })
    .await;

    stop.cancel();
    within_two_seconds(
        "the checker's task to end, after its token was cancelled",
        checker,
    )
    .await
    .expect("the checker's task panicked");

    let checks = fakes.total_hits();
    sleep(ms(100)).await;
    assert_eq!(
        fakes.total_hits(),
        checks,
        "the checker's task has ended, but endpoints are still being checked"
    );
}

#[tokio::test]
async fn the_checker_stops_in_the_middle_of_a_check_and_drops_it() {
    let fakes = Fakes::start().await;
    let endpoints = vec![fakes.endpoint("reports", "/held/reports")];
    let board = Board::new(&endpoints);
    let stop = CancellationToken::new();

    // The gate stays shut, and the client would wait a minute for it.
    let checker = Checker::new(client(secs(60)), endpoints)
        .stop_on(stop.clone())
        .spawn(board);
    eventually("the checker's check to be in flight", || {
        fakes.in_flight() >= 1
    })
    .await;

    stop.cancel();
    within_two_seconds(
        "the checker's task to end, after its token was cancelled while a check was in flight",
        checker,
    )
    .await
    .expect("the checker's task panicked");
    eventually(
        "the check in flight to be dropped, after the checker's task ended",
        || fakes.in_flight() == 0,
    )
    .await;
}

#[tokio::test]
async fn run_returns_once_shutdown_is_cancelled() {
    let (listener, address) = listener().await;
    let shutdown = CancellationToken::new();
    let page = tokio::spawn(run(
        listener,
        router(Board::default()),
        idle_checker(&shutdown),
        shutdown.clone(),
    ));

    // An answered request leaves its connection open for the next one.
    let client = http();
    let response = within_two_seconds(
        "the status page to answer",
        client.get(format!("http://{address}/status")).send(),
    )
    .await;
    assert!(response.is_ok(), "GET /status failed: {response:?}");

    shutdown.cancel();
    within_two_seconds("run to return, after shutdown was cancelled", page)
        .await
        .expect("run panicked")
        .expect("run returned an error");
}

#[tokio::test]
async fn run_lets_a_request_in_flight_finish_before_it_returns() {
    let (listener, address) = listener().await;
    let shutdown = CancellationToken::new();
    let events = Arc::new(Mutex::new(Vec::new()));
    let started = Arc::new(Notify::new());
    let finish = Arc::new(Notify::new());

    // The tests' own route: it answers once the test says so.
    let slow = {
        let (events, started, finish) = (events.clone(), started.clone(), finish.clone());
        move || async move {
            started.notify_one();
            finish.notified().await;
            events.lock().unwrap().push("the request was answered");
            "worth the wait"
        }
    };
    let app: Router = router(Board::default()).route("/slow", get(slow));
    let mut page = tokio::spawn({
        let events = events.clone();
        let running = run(listener, app, idle_checker(&shutdown), shutdown.clone());
        async move {
            let result = running.await;
            events.lock().unwrap().push("run returned");
            result
        }
    });

    let request = tokio::spawn(http().get(format!("http://{address}/slow")).send());
    within_two_seconds(
        "the slow request to reach the status page",
        started.notified(),
    )
    .await;

    shutdown.cancel();
    // Time for a `run` that doesn't wait for requests in flight to return.
    let returned_early = tokio::time::timeout(ms(300), &mut page).await.ok();
    finish.notify_one();

    let response = within_two_seconds("the request in flight to be answered", request)
        .await
        .expect("the request's task panicked")
        .unwrap_or_else(|error| panic!("the request in flight lost its answer: {error}"));
    let body = response.text().await.expect("the whole body");
    assert_eq!(body, "worth the wait");

    let result = match returned_early {
        Some(result) => result,
        None => within_two_seconds("run to return", &mut page).await,
    };
    result
        .expect("run panicked")
        .expect("run returned an error");
    assert_eq!(
        *events.lock().unwrap(),
        ["the request was answered", "run returned"],
        "run returned while a request was still in flight"
    );
}

#[tokio::test]
async fn run_refuses_new_connections_once_it_has_returned() {
    let (listener, address) = listener().await;
    let shutdown = CancellationToken::new();
    let page = tokio::spawn(run(
        listener,
        router(Board::default()),
        idle_checker(&shutdown),
        shutdown.clone(),
    ));
    let response = within_two_seconds(
        "the status page to answer",
        http().get(format!("http://{address}/status")).send(),
    )
    .await;
    assert!(response.is_ok(), "GET /status failed: {response:?}");

    shutdown.cancel();
    within_two_seconds("run to return, after shutdown was cancelled", page)
        .await
        .expect("run panicked")
        .expect("run returned an error");

    let connected = within_two_seconds(
        "a connection to the stopped status page",
        TcpStream::connect(address),
    )
    .await;
    assert!(
        connected.is_err(),
        "run has returned, but the status page still takes connections"
    );
}

#[tokio::test]
async fn run_waits_for_the_checker_to_stop() {
    let (listener, _) = listener().await;
    let shutdown = CancellationToken::new();
    let checker_ended = Arc::new(AtomicBool::new(false));

    // A checker that takes a moment to stop.
    let checker = tokio::spawn({
        let (shutdown, checker_ended) = (shutdown.clone(), checker_ended.clone());
        async move {
            shutdown.cancelled().await;
            sleep(ms(200)).await;
            checker_ended.store(true, Ordering::SeqCst);
        }
    });
    let page = tokio::spawn(run(
        listener,
        router(Board::default()),
        checker,
        shutdown.clone(),
    ));

    shutdown.cancel();
    within_two_seconds("run to return, after shutdown was cancelled", page)
        .await
        .expect("run panicked")
        .expect("run returned an error");
    assert!(
        checker_ended.load(Ordering::SeqCst),
        "run returned before the checker's task had ended"
    );
}

#[tokio::test]
async fn run_reports_a_checker_that_panicked() {
    let (listener, _) = listener().await;
    let shutdown = CancellationToken::new();

    let checker = tokio::spawn({
        let shutdown = shutdown.clone();
        async move {
            shutdown.cancelled().await;
            panic!("the checker fell over on its way out");
        }
    });
    let page = tokio::spawn(run(
        listener,
        router(Board::default()),
        checker,
        shutdown.clone(),
    ));

    shutdown.cancel();
    let result = within_two_seconds("run to return, after shutdown was cancelled", page)
        .await
        .expect("run itself panicked, rather than returning an error");
    assert!(
        result.is_err(),
        "the checker's task panicked, but run returned Ok"
    );
}
