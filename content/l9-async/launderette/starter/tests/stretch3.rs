mod common;

use common::{load, minutes};
use l9_launderette::{Launderette, Load, Programme, WashError, Washed};
use std::collections::BTreeSet;
use tokio::time::{sleep, Instant};

/// How many tasks are still alive on the test's runtime a minute from now,
/// by tokio's clock: spawned and not yet finished or stopped. The minute
/// gives the runtime a turn to wind up any task that was told to stop.
async fn tasks_alive_a_minute_later() -> usize {
    sleep(minutes(1)).await;
    tokio::runtime::Handle::current()
        .metrics()
        .num_alive_tasks()
}

/// Waits for `launderette.next_finished()`, but no more than four hours on
/// tokio's clock, which no wash here needs. On the paused clock a wait that
/// would never end fails at once instead.
async fn next_finished(launderette: &mut Launderette) -> Option<Result<Washed, WashError>> {
    match tokio::time::timeout(minutes(4 * 60), launderette.next_finished()).await {
        Ok(next) => next,
        Err(_) => panic!(
            "still waiting after four hours on tokio's clock for next_finished(): \
             it should hand back a wash as soon as one finishes, or None when none are left"
        ),
    }
}

#[tokio::test(start_paused = true)]
async fn washes_come_back_in_the_order_they_finish() {
    let opened = Instant::now();
    let mut launderette = Launderette::new();
    launderette.start(load(1, Programme::Towels, 7));
    launderette.start(load(2, Programme::Quick, 2));
    launderette.start(load(3, Programme::Cotton, 5));

    for (ticket, finished_at) in [(2, 20), (3, 40), (1, 60)] {
        let washed = next_finished(&mut launderette)
            .await
            .expect("a wash should still be running")
            .expect("every load fits");
        assert_eq!(
            washed.ticket, ticket,
            "ticket {ticket} should finish next, at {finished_at} minutes"
        );
        assert_eq!(opened.elapsed(), minutes(finished_at));
    }
    assert_eq!(next_finished(&mut launderette).await, None);
}

#[tokio::test(start_paused = true)]
async fn takes_as_many_loads_as_come_in() {
    let opened = Instant::now();
    let customers = 12;
    let loads: Vec<Load> = (1..=customers)
        .map(|ticket| load(ticket, Programme::Quick, 3))
        .collect();
    let mut launderette = Launderette::new();
    for load in loads {
        launderette.start(load);
    }

    let mut tickets = BTreeSet::new();
    while let Some(result) = next_finished(&mut launderette).await {
        tickets.insert(result.expect("every load fits").ticket);
    }
    assert_eq!(tickets, (1..=customers).collect::<BTreeSet<u32>>());
    assert_eq!(
        opened.elapsed(),
        minutes(20),
        "twelve quick washes at once take 20 minutes"
    );
}

#[tokio::test(start_paused = true)]
async fn a_wash_that_panics_comes_back_as_a_crash_in_its_turn() {
    let mut launderette = Launderette::new();
    launderette.start(load(1, Programme::Quick, 2));
    launderette.start(load(2, Programme::Wool, 0));

    match next_finished(&mut launderette).await {
        Some(Err(WashError::Crashed(message))) => assert!(
            message.contains("ticket 2 is an empty load"),
            "the crash should carry the panic's message, but it was {message:?}"
        ),
        other => panic!("expected ticket 2 to crash first, but got {other:?}"),
    }
    let washed = next_finished(&mut launderette)
        .await
        .expect("ticket 1 should still be running")
        .expect("ticket 1 fits");
    assert_eq!(washed.ticket, 1);
}

#[tokio::test(start_paused = true)]
async fn closing_stops_every_wash_still_running() {
    let opened = Instant::now();
    let mut launderette = Launderette::new();
    launderette.start(load(1, Programme::Towels, 7));
    launderette.start(load(2, Programme::Quick, 2));
    launderette.start(load(3, Programme::Cotton, 5));

    let first = next_finished(&mut launderette).await;
    assert_eq!(first.map(|result| result.map(|w| w.ticket)), Some(Ok(2)));

    launderette.close();
    assert_eq!(
        next_finished(&mut launderette).await,
        None,
        "after closing, the stopped washes should never come back"
    );
    assert_eq!(
        opened.elapsed(),
        minutes(20),
        "closing should not wait for the washes to finish"
    );
    assert_eq!(
        tasks_alive_a_minute_later().await,
        0,
        "the washes should be stopped, not left running in the background"
    );
}

#[tokio::test(start_paused = true)]
async fn closing_still_hands_back_washes_that_had_finished() {
    let mut launderette = Launderette::new();
    launderette.start(load(1, Programme::Quick, 2));
    launderette.start(load(2, Programme::Wool, 2));
    launderette.start(load(3, Programme::Towels, 7));
    sleep(minutes(35)).await;

    launderette.close();
    let mut tickets = BTreeSet::new();
    while let Some(result) = next_finished(&mut launderette).await {
        tickets.insert(result.expect("every load fits").ticket);
    }
    assert_eq!(
        tickets,
        BTreeSet::from([1, 2]),
        "the two washes done by closing time should still be collected"
    );
    assert_eq!(tasks_alive_a_minute_later().await, 0);
}

#[tokio::test(start_paused = true)]
async fn an_empty_launderette_has_nothing_to_hand_back() {
    let opened = Instant::now();
    let mut launderette = Launderette::new();
    assert_eq!(next_finished(&mut launderette).await, None);
    launderette.close();
    assert_eq!(next_finished(&mut launderette).await, None);
    assert_eq!(opened.elapsed(), minutes(0));
}
