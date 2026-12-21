mod common;

use common::{load, minutes};
use l9_launderette::{wash, wash_in_turn, Programme, WashError};
use tokio::time::{sleep, Instant};

#[test]
fn each_programme_runs_for_its_own_time() {
    assert_eq!(Programme::Quick.duration(), minutes(20));
    assert_eq!(Programme::Wool.duration(), minutes(30));
    assert_eq!(Programme::Cotton.duration(), minutes(40));
    assert_eq!(Programme::Towels.duration(), minutes(60));
}

#[tokio::test(start_paused = true)]
async fn a_wash_takes_as_long_as_its_programme() {
    let opened = Instant::now();
    let washed = wash(&load(1, Programme::Cotton, 8))
        .await
        .expect("an 8 kg load fits the machine");
    assert_eq!(washed.ticket, 1);
    assert_eq!(
        washed.started, opened,
        "the wash should start straight away"
    );
    assert_eq!(
        washed.finished - washed.started,
        minutes(40),
        "a cotton wash takes 40 minutes"
    );
    assert_eq!(opened.elapsed(), minutes(40));
}

#[tokio::test(start_paused = true)]
async fn an_overloaded_wash_goes_off_balance_halfway() {
    let opened = Instant::now();
    let result = wash(&load(2, Programme::Towels, 9)).await;
    assert_eq!(result, Err(WashError::OffBalance { ticket: 2 }));
    assert_eq!(
        opened.elapsed(),
        minutes(30),
        "a 60-minute programme should stop at 30 minutes"
    );
}

#[tokio::test(start_paused = true)]
#[should_panic(expected = "ticket 7 is an empty load")]
async fn an_empty_load_panics() {
    let _ = wash(&load(7, Programme::Quick, 0)).await;
}

#[tokio::test(start_paused = true)]
async fn nothing_washes_until_the_wash_is_awaited() {
    let opened = Instant::now();
    let shirts = load(3, Programme::Quick, 4);
    let washing = wash(&shirts);
    sleep(minutes(15)).await;
    let washed = washing.await.expect("a 4 kg load fits the machine");
    assert_eq!(
        washed.started - opened,
        minutes(15),
        "the wash should start when it is first awaited, not when wash() is called"
    );
    assert_eq!(opened.elapsed(), minutes(35));
}

#[tokio::test(start_paused = true)]
async fn washes_in_turn_take_the_sum_of_their_times() {
    let opened = Instant::now();
    let loads = [
        load(1, Programme::Cotton, 6),
        load(2, Programme::Wool, 2),
        load(3, Programme::Quick, 3),
    ];
    let results = wash_in_turn(&loads).await;
    let washed: Vec<_> = results
        .into_iter()
        .map(|result| result.expect("every load fits the machine"))
        .collect();
    let tickets: Vec<u32> = washed.iter().map(|w| w.ticket).collect();
    assert_eq!(tickets, [1, 2, 3]);
    let starts: Vec<_> = washed.iter().map(|w| w.started - opened).collect();
    assert_eq!(
        starts,
        [minutes(0), minutes(40), minutes(70)],
        "each wash should start when the one before it finishes"
    );
    assert_eq!(
        opened.elapsed(),
        minutes(90),
        "one machine takes 40 + 30 + 20 minutes"
    );
}

#[tokio::test(start_paused = true)]
async fn an_off_balance_load_does_not_stop_the_queue() {
    let opened = Instant::now();
    let loads = [load(1, Programme::Towels, 12), load(2, Programme::Quick, 5)];
    let results = wash_in_turn(&loads).await;
    assert_eq!(results.len(), 2);
    assert_eq!(results[0], Err(WashError::OffBalance { ticket: 1 }));
    let second = results[1].as_ref().expect("the second load fits");
    assert_eq!(second.ticket, 2);
    assert_eq!(
        second.started - opened,
        minutes(30),
        "the second load should start when the first goes off balance"
    );
    assert_eq!(opened.elapsed(), minutes(50));
}
