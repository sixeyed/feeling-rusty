mod common;

use common::{arrives_after, secs, taxi, within_an_hour};
use l9_taxi_rank::stretch1::Outcome;
use l9_taxi_rank::stretch3::{Office, Ticket};
use l9_taxi_rank::Rank;
use tokio::time::{sleep, Instant};
use tokio_util::sync::CancellationToken;

fn ticket(name: &str, outcome: Outcome) -> Ticket {
    Ticket {
        name: name.to_string(),
        outcome,
    }
}

/// On a task of its own, waits `after` and then cancels `token`.
fn cancel_after(token: &CancellationToken, after: std::time::Duration) {
    let token = token.clone();
    tokio::spawn(async move {
        sleep(after).await;
        token.cancel();
    });
}

#[tokio::test(start_paused = true)]
async fn each_booking_gets_a_taxi_as_one_comes() {
    let rank = Rank::new();
    let mut office = Office::new(rank.clone(), CancellationToken::new());
    office.book("Ada", secs(300));
    office.book("Bea", secs(300));
    arrives_after(&rank, secs(10), "Calder 7");
    arrives_after(&rank, secs(20), "Calder 9");

    let tickets = within_an_hour("every booking to end", office.finish()).await;

    let mut picked: Vec<_> = tickets
        .iter()
        .map(|ticket| match &ticket.outcome {
            Outcome::Picked(taxi) => taxi.call_sign.clone(),
            other => panic!("{} should have had a taxi, not {other:?}", ticket.name),
        })
        .collect();
    picked.sort();
    assert_eq!(picked, ["Calder 7", "Calder 9"]);
}

#[tokio::test(start_paused = true)]
async fn shutting_down_stops_every_waiting_booking_at_once() {
    let shutdown = CancellationToken::new();
    let mut office = Office::new(Rank::new(), shutdown.clone());
    office.book("Ada", secs(1800));
    office.book("Bea", secs(1800));
    cancel_after(&shutdown, secs(60));
    let start = Instant::now();

    let tickets = within_an_hour("every booking to end", office.finish()).await;

    assert_eq!(
        tickets,
        vec![
            ticket("Ada", Outcome::Cancelled),
            ticket("Bea", Outcome::Cancelled),
        ]
    );
    assert_eq!(
        start.elapsed(),
        secs(60),
        "every booking should stop the moment the office shuts down"
    );
}

#[tokio::test(start_paused = true)]
async fn shutting_down_tells_every_customer() {
    let shutdown = CancellationToken::new();
    let mut office = Office::new(Rank::new(), shutdown.clone());
    let ada = office.book("Ada", secs(1800));
    let bea = office.book("Bea", secs(1800));

    shutdown.cancel();
    within_an_hour("every booking to end", office.finish()).await;

    assert!(ada.is_cancelled(), "Ada's token should be cancelled");
    assert!(bea.is_cancelled(), "Bea's token should be cancelled");
}

#[tokio::test(start_paused = true)]
async fn shutting_down_tells_a_customer_whose_booking_has_already_ended() {
    let rank = Rank::new();
    let shutdown = CancellationToken::new();
    let mut office = Office::new(rank.clone(), shutdown.clone());
    let ada = office.book("Ada", secs(300));
    arrives_after(&rank, secs(10), "Calder 7");
    cancel_after(&shutdown, secs(20));

    let tickets = within_an_hour("every booking to end", office.finish()).await;
    assert_eq!(
        tickets,
        vec![ticket("Ada", Outcome::Picked(taxi("Calder 7")))]
    );

    sleep(secs(30)).await;
    assert!(
        ada.is_cancelled(),
        "Ada's token should be cancelled when the office shuts down, even after her taxi came"
    );
}

#[tokio::test(start_paused = true)]
async fn one_customer_cancelling_leaves_the_others_waiting() {
    let rank = Rank::new();
    let shutdown = CancellationToken::new();
    let mut office = Office::new(rank.clone(), shutdown.clone());
    let ada = office.book("Ada", secs(300));
    office.book("Bea", secs(300));
    cancel_after(&ada, secs(10));
    arrives_after(&rank, secs(20), "Calder 7");

    let tickets = within_an_hour("every booking to end", office.finish()).await;

    assert_eq!(
        tickets,
        vec![
            ticket("Ada", Outcome::Cancelled),
            ticket("Bea", Outcome::Picked(taxi("Calder 7"))),
        ]
    );
    assert!(
        !shutdown.is_cancelled(),
        "one customer cancelling shouldn't shut the office"
    );
}

#[tokio::test(start_paused = true)]
async fn a_customer_who_cancels_is_let_go_at_once() {
    let rank = Rank::new();
    let mut office = Office::new(rank.clone(), CancellationToken::new());
    let ada = office.book("Ada", secs(1800));
    cancel_after(&ada, secs(10));
    arrives_after(&rank, secs(60), "Calder 7");
    let start = Instant::now();

    let tickets = within_an_hour("every booking to end", office.finish()).await;

    assert_eq!(tickets, vec![ticket("Ada", Outcome::Cancelled)]);
    assert_eq!(
        start.elapsed(),
        secs(10),
        "Ada's booking should stop when she cancels, not when the taxi comes"
    );
}

#[tokio::test(start_paused = true)]
async fn patience_still_runs_out() {
    let mut office = Office::new(Rank::new(), CancellationToken::new());
    office.book("Ada", secs(30));
    let start = Instant::now();

    let tickets = within_an_hour("every booking to end", office.finish()).await;

    assert_eq!(tickets, vec![ticket("Ada", Outcome::GaveUp)]);
    assert_eq!(start.elapsed(), secs(30));
}
