mod common;

use std::collections::HashMap;

use common::{minutes, seconds, within_an_hour};
use l9_chip_shop::{wait_for_ticket, Announcement, Dish, Kitchen, OrderError, Till};
use tokio::sync::broadcast::error::RecvError;
use tokio::sync::{broadcast, mpsc, watch};
use tokio::task::AbortHandle;
use tokio::time::{sleep, sleep_until, Instant};

/// Everything a test needs from a running kitchen.
struct Running {
    till: Till,
    board: watch::Receiver<u32>,
    announcements: broadcast::Receiver<Announcement>,
    kitchen: AbortHandle,
}

/// Starts a kitchen with `stock` on a task of its own, behind a channel
/// with room for eight requests, after taking its board and one listener.
fn start_kitchen(stock: HashMap<Dish, u32>) -> Running {
    let (orders, requests) = mpsc::channel(8);
    let kitchen = Kitchen::new(stock);
    let board = kitchen.now_serving();
    let announcements = kitchen.announcements();
    let kitchen = tokio::spawn(kitchen.run(requests)).abort_handle();
    Running {
        till: Till::new(orders),
        board,
        announcements,
        kitchen,
    }
}

/// On a task of its own, orders each dish in turn through `till`, waiting
/// for each before ordering the next.
fn customer(till: &Till, dishes: &[Dish]) {
    let till = till.clone();
    let dishes = dishes.to_vec();
    tokio::spawn(async move {
        for dish in dishes {
            let _ = till.order(dish).await;
        }
    });
}

fn ready(ticket: u32, dish: Dish) -> Announcement {
    Announcement::Ready { ticket, dish }
}

async fn hear(listener: &mut broadcast::Receiver<Announcement>) -> Result<Announcement, RecvError> {
    within_an_hour("an announcement", listener.recv()).await
}

#[tokio::test(start_paused = true)]
async fn the_board_shows_the_ticket_last_served() {
    let opened = Instant::now();
    let Running { till, board, .. } =
        start_kitchen(HashMap::from([(Dish::Cod, 5), (Dish::Chips, 5)]));
    customer(&till, &[Dish::Cod, Dish::Chips]);

    assert_eq!(
        *board.borrow(),
        0,
        "the board shows 0 before anything is served"
    );
    // Cod is ready at 6 minutes, and the chips after it at 10.
    for (at, serving) in [
        (seconds(5 * 60 + 30), 0),
        (seconds(6 * 60 + 30), 1),
        (seconds(10 * 60 + 30), 2),
    ] {
        sleep_until(opened + at).await;
        assert_eq!(*board.borrow(), serving, "the board at {}s", at.as_secs());
    }
}

#[tokio::test(start_paused = true)]
async fn a_late_look_at_the_board_sees_only_the_latest_number() {
    let Running {
        till, mut board, ..
    } = start_kitchen(HashMap::from([(Dish::Chips, 5)]));
    customer(&till, &[Dish::Chips, Dish::Chips, Dish::Chips]);

    sleep(minutes(13)).await;
    assert!(
        board.has_changed().unwrap(),
        "three orders have been served since the board was read"
    );
    assert_eq!(
        *board.borrow_and_update(),
        3,
        "the board keeps only the latest number: 1 and 2 are gone"
    );
    assert!(!board.has_changed().unwrap(), "3 has been seen now");
}

#[tokio::test(start_paused = true)]
async fn every_listener_hears_every_announcement() {
    let Running {
        till,
        announcements: mut first,
        ..
    } = start_kitchen(HashMap::from([(Dish::Cod, 1), (Dish::Chips, 5)]));
    let mut second = first.resubscribe();
    customer(&till, &[Dish::Cod, Dish::Chips]);

    sleep(minutes(11)).await;
    for listener in [&mut first, &mut second] {
        assert_eq!(hear(listener).await, Ok(Announcement::SoldOut(Dish::Cod)));
        assert_eq!(hear(listener).await, Ok(ready(1, Dish::Cod)));
        assert_eq!(hear(listener).await, Ok(ready(2, Dish::Chips)));
    }
}

#[tokio::test(start_paused = true)]
async fn a_listener_that_falls_behind_is_told_how_many_it_missed() {
    let Running {
        till,
        mut announcements,
        ..
    } = start_kitchen(HashMap::from([(Dish::Sausage, 10)]));
    customer(&till, &[Dish::Sausage; 6]);

    sleep(minutes(19)).await;
    assert_eq!(
        hear(&mut announcements).await,
        Err(RecvError::Lagged(2)),
        "six announcements were made, and the channel keeps the last four"
    );
    for ticket in 3..=6 {
        assert_eq!(
            hear(&mut announcements).await,
            Ok(ready(ticket, Dish::Sausage)),
            "after the lag, the listener carries on from the oldest announcement still kept"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn wait_for_ticket_returns_when_the_board_reaches_it() {
    let opened = Instant::now();
    let Running {
        till, mut board, ..
    } = start_kitchen(HashMap::from([(Dish::Chips, 5)]));
    customer(&till, &[Dish::Chips, Dish::Chips, Dish::Chips]);

    let waited = within_an_hour("ticket 2 on the board", wait_for_ticket(&mut board, 2)).await;
    assert_eq!(waited, Ok(()));
    assert_eq!(
        opened.elapsed(),
        minutes(8),
        "ticket 2 is served at 8 minutes"
    );

    sleep(minutes(5)).await;
    let waited = within_an_hour("ticket 1, long gone", wait_for_ticket(&mut board, 1)).await;
    assert_eq!(waited, Ok(()));
    assert_eq!(
        opened.elapsed(),
        minutes(13),
        "the board is already past ticket 1, so there's nothing to wait for"
    );
}

#[tokio::test(start_paused = true)]
async fn wait_for_ticket_gives_up_when_the_kitchen_goes() {
    let Running {
        till,
        mut board,
        kitchen,
        ..
    } = start_kitchen(HashMap::from([(Dish::Chips, 5)]));
    customer(&till, &[Dish::Chips]);
    tokio::spawn(async move {
        sleep(minutes(10)).await;
        kitchen.abort();
    });

    let waited = within_an_hour(
        "ticket 5, which never comes",
        wait_for_ticket(&mut board, 5),
    )
    .await;
    assert_eq!(waited, Err(OrderError::Closed));
}

#[tokio::test(start_paused = true)]
async fn the_kitchen_carries_on_with_nobody_listening() {
    let Running {
        till,
        board,
        announcements,
        ..
    } = start_kitchen(HashMap::from([(Dish::Cod, 1), (Dish::Chips, 5)]));
    drop(board);
    drop(announcements);

    let cod = within_an_hour("cod, with nobody listening", till.order(Dish::Cod)).await;
    assert_eq!(cod.map(|c| c.ticket), Ok(1));
    let chips = within_an_hour("chips, with nobody listening", till.order(Dish::Chips)).await;
    assert_eq!(
        chips.map(|c| c.ticket),
        Ok(2),
        "the kitchen should carry on when nobody is watching the board or listening"
    );
}
