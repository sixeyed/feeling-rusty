mod common;

use common::{arrives_after, secs, taxi, within_an_hour};
use l9_taxi_rank::{wait_for_taxi, Rank};
use tokio::time::{sleep, Instant};

#[tokio::test(start_paused = true)]
async fn a_taxi_already_on_the_rank_is_taken_at_once() {
    let rank = Rank::new();
    rank.arrive(taxi("Calder 7"));
    let start = Instant::now();

    let got = within_an_hour("wait_for_taxi", wait_for_taxi(&rank, secs(30))).await;

    assert_eq!(got, Some(taxi("Calder 7")));
    assert_eq!(start.elapsed(), secs(0));
    assert!(
        rank.waiting().is_empty(),
        "the taxi should have left the rank"
    );
}

#[tokio::test(start_paused = true)]
async fn a_taxi_that_arrives_in_time_is_taken() {
    let rank = Rank::new();
    arrives_after(&rank, secs(20), "Calder 7");
    let start = Instant::now();

    let got = within_an_hour("wait_for_taxi", wait_for_taxi(&rank, secs(30))).await;

    assert_eq!(got, Some(taxi("Calder 7")));
    assert_eq!(
        start.elapsed(),
        secs(20),
        "should take the taxi as it arrives"
    );
}

#[tokio::test(start_paused = true)]
async fn a_customer_with_no_taxi_coming_gives_up_when_their_patience_runs_out() {
    let rank = Rank::new();
    let start = Instant::now();

    let got = within_an_hour(
        "wait_for_taxi to give up, with no taxi coming and 30 seconds' patience",
        wait_for_taxi(&rank, secs(30)),
    )
    .await;

    assert_eq!(got, None);
    assert_eq!(
        start.elapsed(),
        secs(30),
        "should give up the moment patience runs out"
    );
}

#[tokio::test(start_paused = true)]
async fn a_customer_gives_up_on_time_even_when_a_taxi_is_coming_later() {
    let rank = Rank::new();
    arrives_after(&rank, secs(45), "Calder 7");
    let start = Instant::now();

    let got = within_an_hour("wait_for_taxi", wait_for_taxi(&rank, secs(30))).await;

    assert_eq!(got, None);
    assert_eq!(
        start.elapsed(),
        secs(30),
        "should give up at 30 seconds, not wait for the taxi at 45"
    );
}

#[tokio::test(start_paused = true)]
async fn a_taxi_that_comes_too_late_stays_on_the_rank() {
    let rank = Rank::new();
    arrives_after(&rank, secs(45), "Calder 7");

    let got = within_an_hour("wait_for_taxi", wait_for_taxi(&rank, secs(30))).await;
    assert_eq!(got, None);

    sleep(secs(60)).await;
    assert_eq!(
        rank.waiting(),
        vec![taxi("Calder 7")],
        "a customer who gave up shouldn't take the taxi that came after"
    );
}

#[tokio::test(start_paused = true)]
async fn the_next_customer_gets_the_taxi_the_last_one_gave_up_on() {
    let rank = Rank::new();
    arrives_after(&rank, secs(45), "Calder 7");
    let start = Instant::now();

    let first = within_an_hour("the first customer", wait_for_taxi(&rank, secs(30))).await;
    let second = within_an_hour("the second customer", wait_for_taxi(&rank, secs(60))).await;

    assert_eq!(first, None);
    assert_eq!(second, Some(taxi("Calder 7")));
    assert_eq!(start.elapsed(), secs(45));
}
