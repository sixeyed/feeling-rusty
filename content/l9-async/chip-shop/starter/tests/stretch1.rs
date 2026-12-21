mod common;

use std::collections::HashMap;

use common::{minutes, seconds, within_an_hour};
use l9_chip_shop::{Cooked, Dish, Kitchen, OrderError, Request, Till};
use tokio::sync::{mpsc, oneshot};
use tokio::task::AbortHandle;
use tokio::time::{sleep, timeout, Instant};

/// Ten portions of everything.
fn plenty() -> HashMap<Dish, u32> {
    [Dish::Chips, Dish::Sausage, Dish::Cod, Dish::Haddock]
        .into_iter()
        .map(|dish| (dish, 10))
        .collect()
}

/// Makes a channel with room for eight requests, starts a kitchen with
/// `stock` on a task of its own to read it, and gives back the channel's
/// sender and a handle that can stop the kitchen's task.
fn start_kitchen(stock: HashMap<Dish, u32>) -> (mpsc::Sender<Request>, AbortHandle) {
    let (orders, requests) = mpsc::channel(8);
    let kitchen = tokio::spawn(Kitchen::new(stock).run(requests));
    (orders, kitchen.abort_handle())
}

fn ready_at(cooked: &Cooked, opened: Instant) -> std::time::Duration {
    cooked.ready.duration_since(opened)
}

#[tokio::test(start_paused = true)]
async fn each_customer_gets_their_own_order_back() {
    let opened = Instant::now();
    let (orders, _kitchen) = start_kitchen(plenty());
    let till = Till::new(orders);

    let first = tokio::spawn({
        let till = till.clone();
        async move { till.order(Dish::Cod).await }
    });
    let second = tokio::spawn({
        let till = till.clone();
        async move {
            sleep(seconds(30)).await;
            till.order(Dish::Chips).await
        }
    });

    let first = within_an_hour("the first customer's cod", first)
        .await
        .unwrap()
        .expect("there's plenty of cod");
    let second = within_an_hour("the second customer's chips", second)
        .await
        .unwrap()
        .expect("there are plenty of chips");

    assert_eq!((first.ticket, first.dish), (1, Dish::Cod));
    assert_eq!(ready_at(&first, opened), minutes(6));
    assert_eq!((second.ticket, second.dish), (2, Dish::Chips));
    assert_eq!(
        ready_at(&second, opened),
        minutes(10),
        "the chips go in the fryer after the cod comes out"
    );
}

#[tokio::test(start_paused = true)]
async fn tills_made_separately_share_one_kitchen() {
    let (orders, _kitchen) = start_kitchen(HashMap::from([(Dish::Cod, 1), (Dish::Chips, 5)]));
    let front = Till::new(orders.clone());
    let side = Till::new(orders);

    let cod = within_an_hour("cod from the front till", front.order(Dish::Cod)).await;
    assert_eq!(cod.map(|c| c.ticket), Ok(1));
    let more_cod = within_an_hour("more cod from the side till", side.order(Dish::Cod)).await;
    assert_eq!(
        more_cod,
        Err(OrderError::SoldOut(Dish::Cod)),
        "the front till had the only cod, and both tills share one kitchen's stock"
    );
    let chips = within_an_hour("chips from the side till", side.order(Dish::Chips)).await;
    assert_eq!(
        chips.map(|c| c.ticket),
        Ok(2),
        "both tills share one kitchen's ticket numbers"
    );
}

#[tokio::test(start_paused = true)]
async fn a_sold_out_dish_is_refused_without_frying() {
    let opened = Instant::now();
    let (orders, _kitchen) = start_kitchen(HashMap::from([(Dish::Chips, 5), (Dish::Haddock, 0)]));
    let till = Till::new(orders);

    assert_eq!(
        within_an_hour("an order of haddock", till.order(Dish::Haddock)).await,
        Err(OrderError::SoldOut(Dish::Haddock))
    );
    assert_eq!(
        within_an_hour("an order of sausage", till.order(Dish::Sausage)).await,
        Err(OrderError::SoldOut(Dish::Sausage)),
        "a dish that isn't in the stock at all is sold out too"
    );
    assert_eq!(
        opened.elapsed(),
        minutes(0),
        "nothing should go in the fryer"
    );
    let chips = within_an_hour("an order of chips", till.order(Dish::Chips)).await;
    assert_eq!(
        chips.map(|c| c.ticket),
        Ok(1),
        "a sold-out order shouldn't use up a ticket"
    );
}

#[tokio::test(start_paused = true)]
async fn the_kitchen_answers_a_request_sent_by_hand() {
    let opened = Instant::now();
    let (orders, _kitchen) = start_kitchen(plenty());
    let (reply, answer) = oneshot::channel();

    within_an_hour(
        "send to put a request in the kitchen's queue",
        orders.send(Request {
            dish: Dish::Sausage,
            reply,
        }),
    )
    .await
    .expect("the kitchen is running");
    let cooked = within_an_hour("the kitchen's answer on the oneshot channel", answer)
        .await
        .expect("the kitchen should send an answer through the request's reply")
        .expect("there's plenty of sausage");

    assert_eq!((cooked.ticket, cooked.dish), (1, Dish::Sausage));
    assert_eq!(ready_at(&cooked, opened), minutes(3));
}

#[tokio::test(start_paused = true)]
async fn a_customer_who_walks_out_does_not_stop_the_kitchen() {
    let opened = Instant::now();
    let (orders, _kitchen) = start_kitchen(plenty());
    let till = Till::new(orders);

    let impatient = timeout(minutes(1), till.order(Dish::Haddock)).await;
    assert!(
        impatient.is_err(),
        "haddock takes 7 minutes, so a customer who waits only 1 gives up"
    );

    let chips = within_an_hour("chips after a customer walked out", till.order(Dish::Chips))
        .await
        .expect("the kitchen should still be cooking after a customer walks out");
    assert_eq!(
        (chips.ticket, ready_at(&chips, opened)),
        (2, minutes(11)),
        "the haddock still goes through the fryer first, and the chips come out at 11 minutes"
    );
}

#[tokio::test(start_paused = true)]
async fn ordering_from_a_kitchen_that_has_gone_is_closed() {
    let (orders, requests) = mpsc::channel(8);
    drop(requests);
    let till = Till::new(orders);

    assert_eq!(
        within_an_hour("an order with no kitchen", till.order(Dish::Cod)).await,
        Err(OrderError::Closed)
    );
}

#[tokio::test(start_paused = true)]
async fn an_order_in_the_fryer_when_the_kitchen_stops_is_closed() {
    let (orders, kitchen) = start_kitchen(plenty());
    let till = Till::new(orders);
    let customer = tokio::spawn(async move { till.order(Dish::Haddock).await });

    sleep(minutes(2)).await;
    kitchen.abort();

    let answer = within_an_hour("the order the kitchen was frying", customer)
        .await
        .unwrap();
    assert_eq!(
        answer,
        Err(OrderError::Closed),
        "the kitchen stopped while the haddock was frying, so no answer will come"
    );
}
