mod common;

use std::collections::HashMap;

use common::{minutes, seconds, within_an_hour};
use l9_chip_shop::{wait_for_ticket, Announcement, Cooked, Dish, OrderError, Shop};
use tokio::sync::broadcast::error::RecvError;
use tokio::time::{sleep, Instant};

/// Ten portions of everything.
fn plenty() -> HashMap<Dish, u32> {
    [Dish::Chips, Dish::Sausage, Dish::Cod, Dish::Haddock]
        .into_iter()
        .map(|dish| (dish, 10))
        .collect()
}

/// Closes the shop, but fails the test if that takes more than an hour on
/// the paused clock.
async fn close(shop: Shop) -> Vec<Cooked> {
    within_an_hour(
        "close(): the kitchen stops only when its channel closes, and the channel \
         closes only when every Sender has been dropped. Is one still alive?",
        shop.close(),
    )
    .await
}

/// How many tasks are still alive on the test's runtime a minute from now,
/// by tokio's clock.
async fn tasks_alive_a_minute_later() -> usize {
    sleep(minutes(1)).await;
    tokio::runtime::Handle::current()
        .metrics()
        .num_alive_tasks()
}

fn tickets(cooked: &[Cooked]) -> Vec<(u32, Dish)> {
    cooked.iter().map(|c| (c.ticket, c.dish)).collect()
}

#[tokio::test(start_paused = true)]
async fn closing_time_finishes_the_orders_already_queued() {
    let opened = Instant::now();
    let shop = Shop::open(8, plenty());
    let mut customers = Vec::new();
    for (arrives, dish) in [(0, Dish::Cod), (10, Dish::Chips), (20, Dish::Sausage)] {
        let till = shop.till();
        customers.push(tokio::spawn(async move {
            sleep(seconds(arrives)).await;
            till.order(dish).await
        }));
    }
    sleep(seconds(30)).await;

    let cooked = close(shop).await;

    assert_eq!(
        tickets(&cooked),
        vec![(1, Dish::Cod), (2, Dish::Chips), (3, Dish::Sausage)],
        "close should give back everything cooked today, in the order it came out"
    );
    assert_eq!(
        opened.elapsed(),
        minutes(13),
        "the three queued orders are cooked before the shop closes"
    );
    for customer in customers {
        let answer = within_an_hour("a customer's order", customer)
            .await
            .unwrap();
        assert!(
            answer.is_ok(),
            "every order queued before closing gets cooked, but one got {answer:?}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn close_waits_for_every_till_to_be_put_away() {
    let opened = Instant::now();
    let shop = Shop::open(8, plenty());
    let till = shop.till();
    let late_customer = tokio::spawn(async move {
        sleep(minutes(30)).await;
        till.order(Dish::Haddock).await
        // the till is dropped here, at 37 minutes
    });

    let cooked = close(shop).await;

    assert_eq!(tickets(&cooked), vec![(1, Dish::Haddock)]);
    assert_eq!(
        opened.elapsed(),
        minutes(37),
        "a till still in use keeps the kitchen's channel open, so close waits for it"
    );
    let answer = within_an_hour("the late customer's haddock", late_customer)
        .await
        .unwrap();
    assert_eq!(answer.map(|c| c.ticket), Ok(1));
}

#[tokio::test(start_paused = true)]
async fn closing_a_quiet_shop_returns_at_once() {
    let opened = Instant::now();
    let shop = Shop::open(8, plenty());
    let spare = shop.till();
    drop(spare);

    let cooked = close(shop).await;

    assert_eq!(cooked, vec![]);
    assert_eq!(opened.elapsed(), minutes(0));
}

#[tokio::test(start_paused = true)]
async fn the_board_and_the_announcements_close_with_the_shop() {
    let shop = Shop::open(8, HashMap::from([(Dish::Chips, 5)]));
    let mut board = shop.now_serving();
    let mut listener = shop.announcements();
    let till = shop.till();
    let customer = tokio::spawn(async move {
        let _ = till.order(Dish::Chips).await;
        let _ = till.order(Dish::Chips).await;
    });
    let waiting = tokio::spawn(async move {
        let answer = wait_for_ticket(&mut board, 5).await;
        (answer, *board.borrow())
    });

    close(shop).await;

    let (answer, last) = within_an_hour("wait_for_ticket after closing", waiting)
        .await
        .unwrap();
    assert_eq!(
        answer,
        Err(OrderError::Closed),
        "ticket 5 never comes, and the board goes dark at closing"
    );
    assert_eq!(last, 2, "the board still shows the last ticket served");
    within_an_hour("the customer", customer).await.unwrap();

    for ticket in 1..=2 {
        let heard = within_an_hour("an announcement", listener.recv()).await;
        assert_eq!(
            heard,
            Ok(Announcement::Ready {
                ticket,
                dish: Dish::Chips
            })
        );
    }
    let heard = within_an_hour("the end of the announcements", listener.recv()).await;
    assert_eq!(
        heard,
        Err(RecvError::Closed),
        "once the shop has closed, a listener hears what's left and then that it's over"
    );
}

#[tokio::test(start_paused = true)]
async fn nothing_is_left_running_after_close() {
    let shop = Shop::open(8, plenty());
    let till = shop.till();
    within_an_hour("an order of cod", till.order(Dish::Cod))
        .await
        .expect("there's plenty of cod");
    drop(till);

    close(shop).await;

    assert_eq!(
        tasks_alive_a_minute_later().await,
        0,
        "the kitchen's task should have finished, not been left running"
    );
}
