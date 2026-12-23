mod common;

use common::{minutes, order, within_an_hour};
use l9_chip_shop::{open, Dish, Refused};
use tokio::time::{sleep, timeout, Instant};

#[test]
fn each_dish_has_its_frying_time() {
    assert_eq!(Dish::Chips.frying_time(), minutes(4));
    assert_eq!(Dish::Sausage.frying_time(), minutes(3));
    assert_eq!(Dish::Cod.frying_time(), minutes(6));
    assert_eq!(Dish::Haddock.frying_time(), minutes(7));
}

#[tokio::test(start_paused = true)]
async fn the_fryer_cooks_orders_in_the_order_they_were_placed() {
    let opened = Instant::now();
    let (counter, mut fryer) = open(4);
    within_an_hour("place to put three orders in a queue of four", async {
        for (ticket, dish) in [(1, Dish::Cod), (2, Dish::Chips), (3, Dish::Sausage)] {
            counter
                .place(order(ticket, dish))
                .await
                .expect("the fryer is still there");
        }
    })
    .await;

    for (ticket, dish, ready_at) in [
        (1, Dish::Cod, 6),
        (2, Dish::Chips, 10),
        (3, Dish::Sausage, 13),
    ] {
        let cooked = within_an_hour("fry_next to fry an order in the queue", fryer.fry_next())
            .await
            .expect("there are orders in the queue");
        assert_eq!(
            (cooked.ticket, cooked.dish),
            (ticket, dish),
            "orders should come out in the order they went in"
        );
        assert_eq!(
            cooked.ready.duration_since(opened),
            minutes(ready_at),
            "ticket {ticket} should be ready at {ready_at} minutes, one dish after another"
        );
    }
}

// `place` must stay on the test's own task, not a spawned one. On the
// current-thread runtime the test's own future is polled before spawned tasks
// in the same tick, so a `place` that polls `try_send` with a sleep looks
// again just before the fryer frees a slot, and finishes late, which this
// test catches. A `place` that waits with `send` finishes at 5 minutes
// either way.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_full_queue_makes_place_wait_until_the_fryer_takes_an_order() {
    let opened = Instant::now();
    let (counter, mut fryer) = open(2);
    let placed = within_an_hour("place to put two orders in a queue of two", async {
        (
            counter.place(order(1, Dish::Cod)).await,
            counter.place(order(2, Dish::Chips)).await,
        )
    })
    .await;
    assert_eq!(placed, (Ok(()), Ok(())));
    assert_eq!(
        opened.elapsed(),
        minutes(0),
        "two orders fit in a queue of two without waiting"
    );

    tokio::spawn(async move {
        sleep(minutes(5)).await;
        fryer.fry_next().await
    });
    let third = within_an_hour(
        "place to find room once the fryer takes an order",
        counter.place(order(3, Dish::Haddock)),
    )
    .await;

    assert_eq!(third, Ok(()));
    assert_eq!(
        opened.elapsed(),
        minutes(5),
        "the third order should wait in place until the fryer takes the first one, at 5 minutes"
    );
}

#[tokio::test(start_paused = true)]
async fn place_keeps_waiting_while_the_queue_is_full() {
    let (counter, _fryer) = open(1);
    within_an_hour(
        "place to put one order in a queue of one",
        counter.place(order(1, Dish::Cod)),
    )
    .await
    .expect("the fryer is still there");

    let second = timeout(minutes(10), counter.place(order(2, Dish::Chips))).await;
    assert!(
        second.is_err(),
        "with the queue full and nobody frying, place should still be waiting ten minutes later, \
         but it finished with {second:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn try_place_hands_the_order_back_when_the_queue_is_full() {
    let (counter, mut fryer) = open(2);
    assert_eq!(counter.try_place(order(1, Dish::Cod)), Ok(()));
    assert_eq!(counter.try_place(order(2, Dish::Sausage)), Ok(()));
    assert_eq!(
        counter.try_place(order(3, Dish::Haddock)),
        Err(Refused::QueueFull(order(3, Dish::Haddock))),
        "a third order doesn't fit in a queue of two"
    );

    within_an_hour("fry_next to fry the first order", fryer.fry_next())
        .await
        .expect("there are orders in the queue");
    assert_eq!(
        counter.try_place(order(3, Dish::Haddock)),
        Ok(()),
        "once the fryer has taken an order there's room for one more"
    );
}

#[tokio::test(start_paused = true)]
async fn orders_are_refused_once_the_fryer_has_gone() {
    let (counter, fryer) = open(2);
    drop(fryer);

    let placed = within_an_hour(
        "place to find that the fryer has gone",
        counter.place(order(1, Dish::Cod)),
    )
    .await;
    assert_eq!(placed, Err(Refused::Closed(order(1, Dish::Cod))));
    assert_eq!(
        counter.try_place(order(2, Dish::Chips)),
        Err(Refused::Closed(order(2, Dish::Chips)))
    );
}

#[tokio::test(start_paused = true)]
async fn two_counters_share_one_fryer() {
    let (counter, mut fryer) = open(4);
    let other = counter.clone();
    within_an_hour("place to put three orders in a queue of four", async {
        counter.place(order(1, Dish::Cod)).await.unwrap();
        other.place(order(2, Dish::Sausage)).await.unwrap();
        counter.place(order(3, Dish::Chips)).await.unwrap();
    })
    .await;
    drop(counter);
    drop(other);

    let mut tickets = Vec::new();
    while let Some(cooked) = within_an_hour(
        "fry_next to fry an order or report none left",
        fryer.fry_next(),
    )
    .await
    {
        tickets.push(cooked.ticket);
    }
    assert_eq!(
        tickets,
        vec![1, 2, 3],
        "the fryer should get every order from both counters, then None once both have gone"
    );
}
