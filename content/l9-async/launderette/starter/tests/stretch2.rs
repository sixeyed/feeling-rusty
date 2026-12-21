mod common;

use common::{load, minutes};
use l9_launderette::{wash_on_tasks, Programme, WashError};
use tokio::time::Instant;

#[tokio::test(start_paused = true)]
async fn tasks_wash_every_load_at_once() {
    let opened = Instant::now();
    let loads = [
        load(1, Programme::Towels, 7),
        load(2, Programme::Quick, 2),
        load(3, Programme::Cotton, 5),
    ];
    let results = wash_on_tasks(&loads).await;
    assert_eq!(results.len(), 3);
    for result in &results {
        let washed = result.as_ref().expect("every load fits");
        assert_eq!(
            washed.started - opened,
            minutes(0),
            "ticket {} should start with the others",
            washed.ticket
        );
    }
    assert_eq!(
        opened.elapsed(),
        minutes(60),
        "every load at once takes as long as the longest"
    );
}

#[tokio::test(start_paused = true)]
async fn results_come_back_in_the_order_of_the_loads() {
    let loads = [
        load(10, Programme::Towels, 7),
        load(11, Programme::Quick, 2),
        load(12, Programme::Cotton, 5),
        load(13, Programme::Wool, 1),
    ];
    let results = wash_on_tasks(&loads).await;
    let tickets: Vec<u32> = results
        .iter()
        .map(|result| result.as_ref().expect("every load fits").ticket)
        .collect();
    assert_eq!(tickets, [10, 11, 12, 13]);
}

#[tokio::test(start_paused = true)]
async fn a_wash_that_panics_comes_back_as_a_crash() {
    let loads = [
        load(6, Programme::Quick, 3),
        load(7, Programme::Wool, 0),
        load(8, Programme::Cotton, 4),
    ];
    let results = wash_on_tasks(&loads).await;
    assert_eq!(results.len(), 3);
    match &results[1] {
        Err(WashError::Crashed(message)) => assert!(
            message.contains("ticket 7 is an empty load"),
            "the crash should carry the panic's message, but it was {message:?}"
        ),
        other => panic!("expected ticket 7 to crash, but got {other:?}"),
    }
    assert_eq!(results[0].as_ref().map(|w| w.ticket), Ok(6));
    assert_eq!(results[2].as_ref().map(|w| w.ticket), Ok(8));
}

#[tokio::test(start_paused = true)]
async fn an_off_balance_wash_is_not_a_crash() {
    let opened = Instant::now();
    let results =
        wash_on_tasks(&[load(4, Programme::Towels, 11), load(5, Programme::Quick, 2)]).await;
    assert_eq!(results[0], Err(WashError::OffBalance { ticket: 4 }));
    assert_eq!(results[1].as_ref().map(|w| w.ticket), Ok(5));
    assert_eq!(
        opened.elapsed(),
        minutes(30),
        "the loads should wash at the same time: 30 minutes to go off balance, 20 to finish"
    );
}

#[tokio::test(start_paused = true)]
async fn no_loads_means_no_results() {
    assert!(wash_on_tasks(&[]).await.is_empty());
}
