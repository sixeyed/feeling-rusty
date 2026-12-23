mod common;

use common::{load, minutes};
use l9_launderette::{wash_both, wash_side_by_side, Programme, WashError};
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn side_by_side_takes_as_long_as_the_longer_wash() {
    let opened = Instant::now();
    let (first, second) = wash_side_by_side(
        &load(1, Programme::Cotton, 6),
        &load(2, Programme::Quick, 3),
    )
    .await;
    let first = first.expect("the first load fits");
    let second = second.expect("the second load fits");
    assert_eq!((first.ticket, second.ticket), (1, 2));
    assert_eq!(first.started, opened, "both washes should start at once");
    assert_eq!(second.started, opened, "both washes should start at once");
    assert_eq!(second.finished - opened, minutes(20));
    assert_eq!(
        opened.elapsed(),
        minutes(40),
        "two machines at once take as long as the longer wash, not 40 + 20"
    );
}

#[tokio::test(start_paused = true)]
async fn side_by_side_finishes_one_wash_when_the_other_goes_off_balance() {
    let opened = Instant::now();
    let (first, second) = wash_side_by_side(
        &load(1, Programme::Quick, 10),
        &load(2, Programme::Cotton, 6),
    )
    .await;
    assert_eq!(first, Err(WashError::OffBalance { ticket: 1 }));
    let second = second.expect("the second load fits");
    assert_eq!(second.finished - opened, minutes(40));
    assert_eq!(opened.elapsed(), minutes(40));
}

#[tokio::test(start_paused = true)]
async fn both_gives_back_both_washes_when_neither_fails() {
    let opened = Instant::now();
    let (first, second) = wash_both(&load(1, Programme::Wool, 2), &load(2, Programme::Towels, 7))
        .await
        .expect("both loads fit");
    assert_eq!((first.ticket, second.ticket), (1, 2));
    assert_eq!(first.started, opened);
    assert_eq!(second.started, opened);
    assert_eq!(opened.elapsed(), minutes(60));
}

#[tokio::test(start_paused = true)]
async fn both_stops_at_the_first_failure() {
    let opened = Instant::now();
    let result = wash_both(
        &load(1, Programme::Towels, 7),
        &load(2, Programme::Quick, 9),
    )
    .await;
    assert_eq!(result, Err(WashError::OffBalance { ticket: 2 }));
    assert_eq!(
        opened.elapsed(),
        minutes(10),
        "the second load goes off balance at 10 minutes, and nothing should wait for the first"
    );
}

#[tokio::test(start_paused = true)]
async fn both_reports_whichever_wash_fails_first() {
    let opened = Instant::now();
    let result = wash_both(&load(1, Programme::Wool, 9), &load(2, Programme::Towels, 9)).await;
    assert_eq!(result, Err(WashError::OffBalance { ticket: 1 }));
    assert_eq!(
        opened.elapsed(),
        minutes(15),
        "the first load goes off balance at 15 minutes, before the second at 30"
    );

    let opened = Instant::now();
    let result = wash_both(
        &load(3, Programme::Towels, 9),
        &load(4, Programme::Quick, 9),
    )
    .await;
    assert_eq!(result, Err(WashError::OffBalance { ticket: 4 }));
    assert_eq!(
        opened.elapsed(),
        minutes(10),
        "the second load goes off balance at 10 minutes, before the first at 30"
    );
}
