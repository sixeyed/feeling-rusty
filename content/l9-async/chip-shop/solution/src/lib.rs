//! The Golden Plaice: a chip shop whose counter and fryer talk through
//! tokio's channels.
//!
//! Orders go from the counter to the fryer down an `mpsc` channel with room
//! for only so many. Each order can carry a `oneshot` channel for its answer,
//! the kitchen puts the number it's serving on a `watch` channel and calls
//! out what's ready on a `broadcast` one, and at closing time the kitchen
//! finishes the queue and stops once every sender has gone.

use std::collections::HashMap;
use std::time::Duration;

use tokio::sync::mpsc::error::{SendError, TrySendError};
use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::{sleep, Instant};

/// How many announcements the kitchen's broadcast channel keeps for a
/// listener that hasn't read them yet.
const ANNOUNCEMENT_BACKLOG: usize = 4;

/// Something on the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dish {
    /// 4 minutes in the fryer.
    Chips,
    /// 3 minutes.
    Sausage,
    /// 6 minutes.
    Cod,
    /// 7 minutes.
    Haddock,
}

impl Dish {
    /// How long the dish takes in the fryer.
    pub fn frying_time(self) -> Duration {
        let minutes = match self {
            Dish::Chips => 4,
            Dish::Sausage => 3,
            Dish::Cod => 6,
            Dish::Haddock => 7,
        };
        Duration::from_secs(minutes * 60)
    }
}

/// An order as the counter writes it down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub ticket: u32,
    pub dish: Dish,
}

/// An order that has come out of the fryer, and when, by tokio's clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cooked {
    pub ticket: u32,
    pub dish: Dish,
    pub ready: Instant,
}

/// Why the counter couldn't pass an order on. Either way the order comes
/// back, so nothing is lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The queue for the fryer is full.
    QueueFull(Order),
    /// The fryer has gone, so nobody will ever take the order.
    Closed(Order),
}

/// The counter's end of the order line. Clones share the one line, so any
/// number of people can serve at the counter.
#[derive(Debug, Clone)]
pub struct Counter {
    orders: mpsc::Sender<Order>,
}

/// The fryer's end of the order line. There is only ever one.
#[derive(Debug)]
pub struct Fryer {
    orders: mpsc::Receiver<Order>,
}

/// Opens an order line from the counter to the fryer, with room for `queue`
/// orders waiting.
///
/// # Panics
///
/// Panics if `queue` is 0, as `mpsc::channel` does.
pub fn open(queue: usize) -> (Counter, Fryer) {
    let (sender, receiver) = mpsc::channel(queue);
    (Counter { orders: sender }, Fryer { orders: receiver })
}

impl Counter {
    /// Passes an order to the fryer, waiting for room in the queue if it's
    /// full.
    pub async fn place(&self, order: Order) -> Result<(), Refused> {
        self.orders
            .send(order)
            .await
            .map_err(|SendError(order)| Refused::Closed(order))
    }

    /// Passes an order to the fryer if there's room in the queue now, and
    /// hands it back if there isn't.
    pub fn try_place(&self, order: Order) -> Result<(), Refused> {
        self.orders.try_send(order).map_err(|error| match error {
            TrySendError::Full(order) => Refused::QueueFull(order),
            TrySendError::Closed(order) => Refused::Closed(order),
        })
    }
}

impl Fryer {
    /// Waits for the next order in the queue and fries it. `None` once
    /// every `Counter` has gone and the queue is empty.
    pub async fn fry_next(&mut self) -> Option<Cooked> {
        let order = self.orders.recv().await?;
        Some(fry(order.ticket, order.dish).await)
    }
}

/// Fries one dish, and says when it came out.
async fn fry(ticket: u32, dish: Dish) -> Cooked {
    sleep(dish.frying_time()).await;
    Cooked {
        ticket,
        dish,
        ready: Instant::now(),
    }
}

/// Why an order didn't come back cooked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderError {
    /// There's none of the dish left.
    SoldOut(Dish),
    /// The kitchen has gone, before or while it had the order.
    Closed,
}

/// An order on its way to the kitchen, with the channel for its answer.
#[derive(Debug)]
pub struct Request {
    pub dish: Dish,
    pub reply: oneshot::Sender<Result<Cooked, OrderError>>,
}

/// A till at the counter. It holds only the sending end of the kitchen's
/// channel, so clones are cheap and every till talks to the same kitchen.
#[derive(Debug, Clone)]
pub struct Till {
    orders: mpsc::Sender<Request>,
}

impl Till {
    /// A till that sends its orders down `orders`.
    pub fn new(orders: mpsc::Sender<Request>) -> Till {
        Till { orders }
    }

    /// Orders a dish and waits for it to come back cooked.
    pub async fn order(&self, dish: Dish) -> Result<Cooked, OrderError> {
        let (reply, answer) = oneshot::channel();
        self.orders
            .send(Request { dish, reply })
            .await
            .map_err(|_| OrderError::Closed)?;
        answer.await.unwrap_or(Err(OrderError::Closed))
    }
}

/// Something the kitchen calls out to everyone listening.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Announcement {
    /// An order is ready to collect.
    Ready { ticket: u32, dish: Dish },
    /// The last portion of a dish has gone into the fryer.
    SoldOut(Dish),
}

/// The kitchen: the stock, the ticket numbers and the fryer, owned by the
/// one task that runs it.
#[derive(Debug)]
pub struct Kitchen {
    stock: HashMap<Dish, u32>,
    last_ticket: u32,
    now_serving: watch::Sender<u32>,
    announcements: broadcast::Sender<Announcement>,
}

impl Kitchen {
    /// A kitchen with `stock` portions of each dish. A dish that isn't in
    /// the map has none.
    pub fn new(stock: HashMap<Dish, u32>) -> Kitchen {
        let (announcements, _) = broadcast::channel(ANNOUNCEMENT_BACKLOG);
        Kitchen {
            stock,
            last_ticket: 0,
            now_serving: watch::Sender::new(0),
            announcements,
        }
    }

    /// The board over the counter: the ticket last served, 0 until then.
    pub fn now_serving(&self) -> watch::Receiver<u32> {
        self.now_serving.subscribe()
    }

    /// Everything the kitchen calls out from now on.
    pub fn announcements(&self) -> broadcast::Receiver<Announcement> {
        self.announcements.subscribe()
    }

    /// Answers requests one at a time, in the order they come, until every
    /// sender has gone and the queue is empty. Gives back everything it
    /// cooked, in the order it came out.
    pub async fn run(mut self, mut requests: mpsc::Receiver<Request>) -> Vec<Cooked> {
        let mut cooked = Vec::new();
        while let Some(Request { dish, reply }) = requests.recv().await {
            let answer = self.cook(dish).await;
            if let Ok(done) = &answer {
                cooked.push(done.clone());
            }
            // A customer who has walked out has dropped their receiver;
            // their food is wasted, but the kitchen carries on.
            let _ = reply.send(answer);
        }
        cooked
    }

    /// Takes a portion from the stock and fries it, or says it's sold out.
    async fn cook(&mut self, dish: Dish) -> Result<Cooked, OrderError> {
        let left = self
            .stock
            .get_mut(&dish)
            .filter(|left| **left > 0)
            .ok_or(OrderError::SoldOut(dish))?;
        *left -= 1;
        if *left == 0 {
            self.announce(Announcement::SoldOut(dish));
        }
        self.last_ticket += 1;
        let cooked = fry(self.last_ticket, dish).await;
        self.now_serving.send_replace(cooked.ticket);
        self.announce(Announcement::Ready {
            ticket: cooked.ticket,
            dish,
        });
        Ok(cooked)
    }

    /// Calls something out. With nobody listening, nobody hears it, and
    /// that's not an error.
    fn announce(&self, announcement: Announcement) {
        let _ = self.announcements.send(announcement);
    }
}

/// Waits until the board shows `ticket` or a later one. `Err(Closed)` if the
/// kitchen goes before it gets there.
pub async fn wait_for_ticket(
    board: &mut watch::Receiver<u32>,
    ticket: u32,
) -> Result<(), OrderError> {
    board
        .wait_for(|serving| *serving >= ticket)
        .await
        .map(|_| ())
        .map_err(|_| OrderError::Closed)
}

/// The whole shop: a kitchen running on a task of its own, and the tills,
/// board and announcements that talk to it.
#[derive(Debug)]
pub struct Shop {
    till: Till,
    kitchen: JoinHandle<Vec<Cooked>>,
    now_serving: watch::Receiver<u32>,
    announcements: broadcast::Receiver<Announcement>,
}

impl Shop {
    /// Opens the shop: starts the kitchen with `stock`, behind a queue with
    /// room for `queue` orders.
    pub fn open(queue: usize, stock: HashMap<Dish, u32>) -> Shop {
        let (orders, requests) = mpsc::channel(queue);
        let kitchen = Kitchen::new(stock);
        let now_serving = kitchen.now_serving();
        let announcements = kitchen.announcements();
        Shop {
            till: Till::new(orders),
            kitchen: tokio::spawn(kitchen.run(requests)),
            now_serving,
            announcements,
        }
    }

    /// Another till for the counter.
    pub fn till(&self) -> Till {
        self.till.clone()
    }

    /// The board over the counter.
    pub fn now_serving(&self) -> watch::Receiver<u32> {
        self.now_serving.clone()
    }

    /// Everything the kitchen calls out from now on.
    pub fn announcements(&self) -> broadcast::Receiver<Announcement> {
        self.announcements.resubscribe()
    }

    /// Closing time: takes no more orders from the shop's own till, waits
    /// for every other till to be put away and every order in the queue to
    /// be cooked, and gives back everything cooked today.
    ///
    /// # Panics
    ///
    /// Panics if the kitchen's task panicked.
    pub async fn close(self) -> Vec<Cooked> {
        drop(self.till);
        self.kitchen.await.expect("the kitchen's task panicked")
    }
}
