mod common;

use std::time::Duration;

use common::{arrives_after, secs, taxi, within_an_hour};
use l9_taxi_rank::stretch1::{book, Outcome};
use l9_taxi_rank::Rank;
use tokio::sync::oneshot;
use tokio::time::{sleep, Instant};

/// A customer who sends a cancel `after` this long.
fn cancels_after(after: Duration) -> oneshot::Receiver<()> {
    let (customer, cancel) = oneshot::channel();
    tokio::spawn(async move {
        sleep(after).await;
        let _ = customer.send(());
    });
    cancel
}

/// A customer who hangs up `after` this long, without sending anything.
fn hangs_up_after(after: Duration) -> oneshot::Receiver<()> {
    let (customer, cancel) = oneshot::channel::<()>();
    tokio::spawn(async move {
        sleep(after).await;
        drop(customer);
    });
    cancel
}

#[tokio::test(start_paused = true)]
async fn a_taxi_that_comes_first_is_taken() {
    let rank = Rank::new();
    arrives_after(&rank, secs(20), "Calder 7");
    let (_customer, cancel) = oneshot::channel();
    let start = Instant::now();

    let outcome = within_an_hour("book", book(&rank, secs(300), cancel)).await;

    assert_eq!(outcome, Outcome::Picked(taxi("Calder 7")));
    assert_eq!(start.elapsed(), secs(20));
}

#[tokio::test(start_paused = true)]
async fn a_customer_who_cancels_is_told_at_once() {
    let rank = Rank::new();
    arrives_after(&rank, secs(60), "Calder 7");
    let start = Instant::now();

    let outcome = within_an_hour("book", book(&rank, secs(300), cancels_after(secs(10)))).await;

    assert_eq!(outcome, Outcome::Cancelled);
    assert_eq!(
        start.elapsed(),
        secs(10),
        "the booking should end when the customer cancels, not when the taxi comes"
    );
}

#[tokio::test(start_paused = true)]
async fn a_customer_who_cancels_with_no_taxi_coming_is_told_at_once() {
    let rank = Rank::new();
    let start = Instant::now();

    let outcome = within_an_hour("book", book(&rank, secs(1800), cancels_after(secs(10)))).await;

    assert_eq!(outcome, Outcome::Cancelled);
    assert_eq!(
        start.elapsed(),
        secs(10),
        "the booking should end when the customer cancels, not when their patience runs out"
    );
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_booking_leaves_the_taxi_on_the_rank() {
    let rank = Rank::new();
    arrives_after(&rank, secs(60), "Calder 7");

    let outcome = within_an_hour("book", book(&rank, secs(300), cancels_after(secs(10)))).await;
    assert_eq!(outcome, Outcome::Cancelled);

    sleep(secs(120)).await;
    assert_eq!(rank.waiting(), vec![taxi("Calder 7")]);
}

#[tokio::test(start_paused = true)]
async fn a_customer_who_hangs_up_has_cancelled() {
    let rank = Rank::new();
    arrives_after(&rank, secs(60), "Calder 7");
    let start = Instant::now();

    let outcome = within_an_hour("book", book(&rank, secs(300), hangs_up_after(secs(10)))).await;

    assert_eq!(
        outcome,
        Outcome::Cancelled,
        "hanging up should end the booking just as a cancel does"
    );
    assert_eq!(start.elapsed(), secs(10));
}

#[tokio::test(start_paused = true)]
async fn patience_still_runs_out() {
    let rank = Rank::new();
    let (_customer, cancel) = oneshot::channel();
    let start = Instant::now();

    let outcome = within_an_hour("book", book(&rank, secs(30), cancel)).await;

    assert_eq!(outcome, Outcome::GaveUp);
    assert_eq!(start.elapsed(), secs(30));
}
