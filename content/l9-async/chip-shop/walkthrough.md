<!-- stage: core -->
```rust
#[derive(Debug, Clone)]
pub struct Counter {
    orders: mpsc::Sender<Order>,
}

#[derive(Debug)]
pub struct Fryer {
    orders: mpsc::Receiver<Order>,
}

pub fn open(queue: usize) -> (Counter, Fryer) {
    let (sender, receiver) = mpsc::channel(queue);
    (Counter { orders: sender }, Fryer { orders: receiver })
}

impl Counter {
    pub async fn place(&self, order: Order) -> Result<(), Refused> {
        self.orders
            .send(order)
            .await
            .map_err(|SendError(order)| Refused::Closed(order))
    }

    pub fn try_place(&self, order: Order) -> Result<(), Refused> {
        self.orders.try_send(order).map_err(|error| match error {
            TrySendError::Full(order) => Refused::QueueFull(order),
            TrySendError::Closed(order) => Refused::Closed(order),
        })
    }
}

impl Fryer {
    pub async fn fry_next(&mut self) -> Option<Cooked> {
        let order = self.orders.recv().await?;
        Some(fry(order.ticket, order.dish).await)
    }
}

async fn fry(ticket: u32, dish: Dish) -> Cooked {
    sleep(dish.frying_time()).await;
    Cooked { ticket, dish, ready: Instant::now() }
}
```

`frying_time` is a `match`, as Launderette's `duration` was. `SendError` is a tuple struct with a public field, so the closure's parameter can be a pattern that takes the order straight out.

The backpressure is all tokio's. A bounded channel holds a slot for each message, and `send` waits for a free one. The slot comes free when the receiver takes a message with `recv`, not when the fryer has finished with it, so the test's third order goes in at five minutes, the moment `fry_next` takes the cod, and not six minutes after. While `place` waits it gives its thread back, and the paused clock moves on to the fryer's timer.

That's why a polling `place` fails. A loop of `try_send` and `yield_now` is never waiting on anything, so tokio never sees an idle runtime and never moves the clock: the fryer's five minutes never come. With a `sleep` between tries, it notices the room late. `send` is woken by the receiver itself, at the right instant.

`send` has a catch in a `select!` or a `timeout`: if it's dropped while waiting, the message goes with it, as tokio's documentation warns. The test that gives up on `place` after an hour loses that order. `Sender::reserve` waits for a slot without a message, and gives a `Permit` whose `send` can't fail, for when the order must not be lost.

An unbounded channel would pass the ordering tests and fail the rest: nothing ever waits, and a fryer that falls behind lets the queue grow until memory runs out. The bound is a decision about how far behind the consumer is allowed to fall.

<!-- stage: stretch1 -->
```rust
impl Till {
    pub async fn order(&self, dish: Dish) -> Result<Cooked, OrderError> {
        let (reply, answer) = oneshot::channel();
        self.orders
            .send(Request { dish, reply })
            .await
            .map_err(|_| OrderError::Closed)?;
        answer.await.unwrap_or(Err(OrderError::Closed))
    }
}

impl Kitchen {
    pub fn new(stock: HashMap<Dish, u32>) -> Kitchen {
        Kitchen { stock, last_ticket: 0 }
    }

    pub async fn run(mut self, mut requests: mpsc::Receiver<Request>) {
        while let Some(Request { dish, reply }) = requests.recv().await {
            let answer = self.cook(dish).await;
            let _ = reply.send(answer);
        }
    }

    async fn cook(&mut self, dish: Dish) -> Result<Cooked, OrderError> {
        let left = self
            .stock
            .get_mut(&dish)
            .filter(|left| **left > 0)
            .ok_or(OrderError::SoldOut(dish))?;
        *left -= 1;
        self.last_ticket += 1;
        Ok(fry(self.last_ticket, dish).await)
    }
}
```

`run` takes `self` by value, so the kitchen moves into the task that runs it, and from then on nothing else can reach the stock or the ticket numbers. Every change to them happens in one loop, one request at a time, so there's no moment where two orders both see the last cod. That's the guarantee a `Mutex` gives, without the lock: no guard to hold across an `.await`, and no way to forget one. The ordering is the channel's.

The till is a handle: a `Sender` and nothing else, so cloning it is cheap and every clone talks to the same kitchen. Tokio's own tutorial builds a client this way, and Alice Ryhl's article "Actors with Tokio" is the longer guide to the pattern.

Each request carries its own way home. The till makes a `oneshot` pair, sends one half with the dish and waits on the other, so two customers can't get each other's food however the requests interleave. Both ways the kitchen can vanish end in `Closed`: `send` fails when the receiver has gone, and `answer` gives `Err` when the request was dropped unanswered, which is what an aborted task does to everything it holds.

`let _ = reply.send(answer)` is deliberate. A customer who gave up dropped their receiver, and an `unwrap` there would bring down the kitchen and every order behind them, which is what the walk-out test catches. The fried haddock is wasted, but the shop stays open.

The `Mutex` version can work, but the stock check, the ticket and the frying would have to happen under one lock held across the fryer's sleep, and every till would queue on the lock with no limit, where the channel's bound gives backpressure as well.

<!-- stage: stretch2 -->
```rust
const ANNOUNCEMENT_BACKLOG: usize = 4;

impl Kitchen {
    pub fn new(stock: HashMap<Dish, u32>) -> Kitchen {
        let (announcements, _) = broadcast::channel(ANNOUNCEMENT_BACKLOG);
        Kitchen {
            stock,
            last_ticket: 0,
            now_serving: watch::Sender::new(0),
            announcements,
        }
    }

    pub fn now_serving(&self) -> watch::Receiver<u32> {
        self.now_serving.subscribe()
    }

    pub fn announcements(&self) -> broadcast::Receiver<Announcement> {
        self.announcements.subscribe()
    }

    async fn cook(&mut self, dish: Dish) -> Result<Cooked, OrderError> {
        // ... the stock check, as before
        *left -= 1;
        if *left == 0 {
            self.announce(Announcement::SoldOut(dish));
        }
        self.last_ticket += 1;
        let cooked = fry(self.last_ticket, dish).await;
        self.now_serving.send_replace(cooked.ticket);
        self.announce(Announcement::Ready { ticket: cooked.ticket, dish });
        Ok(cooked)
    }

    fn announce(&self, announcement: Announcement) {
        let _ = self.announcements.send(announcement);
    }
}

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
```

The two channels answer different questions. The board answers "where have they got to?", and only the latest answer matters, so `watch` keeps one value and a reader who looks late sees 3, never 1 and 2. That's also why it can't fall behind: there's nothing to queue. The announcements answer "what happened?", where every event matters, so `broadcast` gives each listener its own place in a shared ring of messages, and a listener that stops reading eventually finds the ring has gone round without it. `Lagged(2)` is tokio being honest about that: the listener carries on from the oldest message still kept, knowing two are lost. A listener that can't afford to lose anything shouldn't be on a `broadcast`; one that only needs the state can read the `watch` instead.

`wait_for` checks the current value before it waits, so a customer whose number is already up returns at once, and it gives `Err` only once the sender has gone and the last value didn't pass. Its closure takes `&u32`, hence `*serving`.

Both `send`s fail with nobody listening, and both failures are fine here. `watch::Sender::send` has a second effect: when it fails, the value isn't kept, so a receiver that subscribes afterwards would see an old number. `send_replace` always stores it, as does `send_modify`. The tests that drop every receiver catch an `unwrap` on either.

Taking the `Receiver` from `broadcast::channel` and dropping it is fine: it doesn't close the channel, since only senders do that, and `subscribe` makes new ones.

<!-- stage: stretch3 -->
```rust
pub struct Shop {
    till: Till,
    kitchen: JoinHandle<Vec<Cooked>>,
    now_serving: watch::Receiver<u32>,
    announcements: broadcast::Receiver<Announcement>,
}

impl Shop {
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

    pub fn till(&self) -> Till {
        self.till.clone()
    }

    pub fn now_serving(&self) -> watch::Receiver<u32> {
        self.now_serving.clone()
    }

    pub fn announcements(&self) -> broadcast::Receiver<Announcement> {
        self.announcements.resubscribe()
    }

    pub async fn close(self) -> Vec<Cooked> {
        drop(self.till);
        self.kitchen.await.expect("the kitchen's task panicked")
    }
}
```

`run` gathers each `Ok` answer into a `Vec` before sending it, and returns the `Vec` when its loop ends.

A channel closes when its last `Sender` is dropped, and not before. `recv` then hands over whatever is still queued, and only after that gives `None`. That's a graceful shutdown with no extra machinery: the queue is finished, every customer in it is answered, and the kitchen stops by itself. Closing waits for tills in customers' hands for the same reason, and that's a feature: an order from a till still in use is never refused.

It's also the trap. Without `drop(self.till)`, the shop's own till lives until `close` returns, `close` is waiting for the kitchen, and the kitchen is waiting for that till: a deadlock with no lock in it. `let Shop { kitchen, .. } = self;` has the same bug, and so does `till: _` in the pattern: a field that isn't moved out goes with what's left of `self`, at the end of the function. A `Sender` cloned into a struct that lives for ever, or a background task that never ends, does the same in a bigger program.

The board and the announcements close the same way. Their senders were fields of the `Kitchen`, which `run` took by value, so when `run` returns they're dropped, and every waiting reader is told. The `Shop`'s own `watch::Receiver` and `broadcast::Receiver` keep nothing open.

When some senders are out of your reach, `Receiver::close` refuses new messages while the receiver drains the queue. A `CancellationToken`, from Taxi rank, stops a loop that has no channel to close.
