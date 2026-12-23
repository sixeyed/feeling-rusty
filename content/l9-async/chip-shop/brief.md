The Golden Plaice is a chip shop on the market square in Todmorden. Orders are taken at the counter, cooked in the fryer at the back, and handed out under a board that shows the number being served. Over four stages you'll connect them with tokio's channels: a queue to the fryer that pushes back when it's full, an answer for each order from a kitchen that one task owns, a board and announcements that everyone can read, and a closing time that finishes the queue before the lights go off.

`Cargo.toml` already has what every stage needs: `tokio` with the `macros`, `rt`, `sync` and `time` features, and tokio's `test-util` for the paused clock in the tests. Every channel in this challenge is in `tokio::sync`.

**The tests.** As in the earlier challenges, every test that waits runs under `#[tokio::test(start_paused = true)]`, so a seven-minute haddock takes no time at all, and the tests check times exactly with `tokio::time::Instant`. Every test also waits for your code with an hour's limit: if your code would wait for ever, the paused clock jumps straight to the hour and the test fails at once with "still waiting after an hour for ...", saying what it was waiting for.

<!-- stage: core -->
The starter has the menu and the paperwork:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dish { Chips, Sausage, Cod, Haddock }

pub struct Order { pub ticket: u32, pub dish: Dish }

pub struct Cooked {
    pub ticket: u32,
    pub dish: Dish,
    pub ready: Instant,      // tokio::time::Instant: when it came out of the fryer
}

pub enum Refused {
    QueueFull(Order),        // no room in the queue just now
    Closed(Order),           // the fryer has gone, so nobody will ever take it
}
```

**A bounded channel.** Taxi rank's phone line was an `mpsc` channel: any number of `Sender`s, one `Receiver`, and `recv().await` gives `Some(message)` or, once every `Sender` has been dropped and nothing is left in it, `None`. Its other half is sending. `mpsc::channel(n)` makes a *bounded* channel, with room for `n` messages waiting. `send(message).await` puts one in, and if `n` are already waiting it waits until the receiver takes one. That wait is *backpressure*: a producer that's faster than its consumer is slowed to the consumer's pace, rather than piling up work without limit. `try_send(message)` never waits: it hands the message back in an error if there's no room. Here they are on a print queue:

```rust
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::{SendError, TrySendError};

let (jobs, mut printer) = mpsc::channel::<String>(3);    // room for three jobs

// waits while three jobs are queued; Err(SendError(job)) if the printer has gone
if let Err(SendError(job)) = jobs.send("report.pdf".to_string()).await {
    println!("no printer for {job}");
}

match jobs.try_send("poster.pdf".to_string()) {
    Ok(()) => println!("queued"),
    Err(TrySendError::Full(job)) => println!("queue full, try {job} later"),
    Err(TrySendError::Closed(job)) => println!("no printer for {job}"),
}

let next = printer.recv().await;    // Some(job), or None
```

Both errors give the message back, so nothing is lost. A `Sender` is `Clone`, and every clone sends into the same channel. The `Receiver` isn't, and `recv` takes `&mut self`: there's only ever one consumer. `mpsc::unbounded_channel()` has no limit at all, and its `send` never waits, which is exactly what this stage isn't. `mpsc::channel(0)` panics with "mpsc bounded channel requires buffer > 0".

The counter and the fryer each hold one end of the order line. `Counter` and `Fryer` are in the starter with no fields: add what they need. Write these:

```rust
impl Dish {
    pub fn frying_time(self) -> Duration    // std::time::Duration
}

pub fn open(queue: usize) -> (Counter, Fryer)

impl Counter {                               // derives Clone
    pub async fn place(&self, order: Order) -> Result<(), Refused>
    pub fn try_place(&self, order: Order) -> Result<(), Refused>
}

impl Fryer {
    pub async fn fry_next(&mut self) -> Option<Cooked>
}
```

- `frying_time` is 4 minutes for `Chips`, 3 for `Sausage`, 6 for `Cod` and 7 for `Haddock`.
- `open` makes an order line with room for `queue` orders waiting for the fryer. A clone of the `Counter` places orders on the same line.
- `place` passes the order to the fryer, and if the queue is full, waits until there's room. If the fryer has gone, it gives the order back in `Refused::Closed`.
- `try_place` doesn't wait: with the queue full it gives the order back in `Refused::QueueFull`, and with the fryer gone in `Refused::Closed`.
- `fry_next` waits for the next order in the queue, fries it for its frying time with `tokio::time::sleep`, and gives back what came out, with `ready` as `Instant::now()` from `tokio::time`. Orders come out in the order they went in. Once every `Counter` has gone and the queue is empty, it gives `None`.

```rust
let (counter, mut fryer) = open(2);
counter.place(Order { ticket: 1, dish: Dish::Cod }).await?;
counter.place(Order { ticket: 2, dish: Dish::Chips }).await?;
// a third place() waits here until the fryer takes the cod
let cod = fryer.fry_next().await;    // Some(Cooked { ticket: 1, .. }), six minutes later
```

The tests check that a third order in a queue of two waits in `place` until the moment the fryer takes the first, and no longer. Wait with `send`. A `place` that tries `try_send` in a loop and calls `tokio::task::yield_now()` between tries never lets the paused clock move, so the fryer never gets to its order and the test waits for ever, until the runner stops it after 30 seconds. With a `sleep` between tries it notices the room late, and either the test says so or, with a short sleep, the wake-ups add up until the runner stops it. On the starter every test fails with a message such as "not yet implemented: how long does Cod take to fry?".

<!-- stage: stretch1 -->
The counter shouldn't need to know which order the fryer is on. Each customer should be able to place an order and wait for *their own* food, while the kitchen keeps the stock and the ticket numbers. Shared state like that could go behind an `Arc<Mutex<...>>`, as in Level 6, but here it goes to one owner: a task that holds it, and a channel that carries requests to that task. Nobody else can touch the state, so nothing is locked.

**An answer for each message.** A request carries a `oneshot::Sender`, from Taxi rank, for its answer. The task sends the answer down it, and the asker awaits the matching `Receiver`. `oneshot::Sender::send` takes the sender by value, since it can only be used once, and gives `Err(value)` back if the `Receiver` has been dropped because the asker stopped waiting. A `Receiver` gives `Err(RecvError)` if its `Sender` is dropped without sending. Here's a turnstile that counts visitors:

```rust
use tokio::sync::{mpsc, oneshot};

struct Ask {
    reply: oneshot::Sender<u64>,
}

async fn turnstile(mut asks: mpsc::Receiver<Ask>) {
    let mut visitors = 0;                       // only this task ever touches it
    while let Some(Ask { reply }) = asks.recv().await {
        visitors += 1;
        let _ = reply.send(visitors);           // the visitor may have stopped waiting
    }
}

// a visitor, holding a clone of the Sender<Ask>
let (reply, answer) = oneshot::channel();
asks.send(Ask { reply }).await.expect("the turnstile is there");
let number = answer.await.expect("the turnstile answered");
```

The task that owns the state is often called an *actor*, and the cheap, cloneable thing that sends to it a *handle*. Write the kitchen and the till that talks to it:

```rust
pub enum OrderError {
    SoldOut(Dish),
    Closed,          // the kitchen went before answering
}

pub struct Request {
    pub dish: Dish,
    pub reply: oneshot::Sender<Result<Cooked, OrderError>>,
}

#[derive(Clone)]
pub struct Till { /* only the Sender<Request> */ }

impl Till {
    pub fn new(orders: mpsc::Sender<Request>) -> Till
    pub async fn order(&self, dish: Dish) -> Result<Cooked, OrderError>
}

pub struct Kitchen { /* your fields */ }

impl Kitchen {
    pub fn new(stock: HashMap<Dish, u32>) -> Kitchen
    pub async fn run(self, requests: mpsc::Receiver<Request>)
}
```

`OrderError` derives `Debug`, `Clone`, `PartialEq` and `Eq`, as the tests compare it, and `Request` derives `Debug`.

- `Kitchen::new` starts with `stock` portions of each dish. A dish that isn't in the map has none.
- `run` answers requests one at a time, in the order they come. A dish with no portions left is answered `Err(OrderError::SoldOut(dish))` at once: no ticket, no frying. Otherwise it takes a portion, gives the order the next ticket, 1 for the first, fries it as `fry_next` did, and answers `Ok(Cooked)`. It keeps going until every sender has gone and the queue is empty.
- A customer who stops waiting doesn't stop the kitchen. Their dish has already gone in, so it's still fried, and the kitchen carries on with the next.
- `Till::order` sends a request and waits for its answer. It gives `Err(OrderError::Closed)` if the kitchen has gone before the request is sent, or goes while it has the request.

The tests make the channel themselves, start `Kitchen::new(stock).run(requests)` on a task with `tokio::spawn`, and make tills from the sender with `Till::new`, sometimes two from separate clones of it. So whatever the stock and the ticket numbers are, they can only live in the kitchen's task. One test sends a `Request` of its own straight down the channel. To stop the kitchen, the tests keep the `AbortHandle` that `JoinHandle::abort_handle()` gives, which stops the task, as `abort_all` stopped every wash in Launderette.

Until these exist, the stage's tests stop with **E0432** "unresolved imports `l9_chip_shop::Kitchen`, `l9_chip_shop::OrderError`, `l9_chip_shop::Request`, `l9_chip_shop::Till`".

<!-- stage: stretch2 -->
Customers want to know when to come to the counter. The shop has two ways to tell them: the board over the counter, which shows the ticket last served, and announcements called out from the kitchen. They're two different kinds of channel, each with many readers.

**`watch`: the latest value.** A `watch` channel holds one value. Every `Receiver` can read the current value, and wait for it to change, but nobody sees the values in between: a reader who looks away for ten minutes sees only the latest. `watch::channel(initial)` makes a `Sender` and a `Receiver`, and `watch::Sender::new(initial)` makes a `Sender` alone. `sender.subscribe()` makes another receiver, and a receiver can be cloned.

Receiving:

- `borrow()` reads the value.
- `has_changed()` says whether it changed since this receiver last marked it seen.
- `borrow_and_update()` reads it and marks it seen.
- `changed().await` waits for a value it hasn't seen.
- `wait_for(condition).await` waits for a value that meets a condition, checking the current one first.

The last two give `Err(RecvError)` once the `Sender` has gone and there's nothing more to wait for.

Sending:

- `send(value)` gives an `Err` when no receiver exists, and then the value isn't kept for a receiver that subscribes later.
- `send_replace(value)` always keeps it.

**`broadcast`: every message, to every reader.** A `broadcast` channel delivers each message to every `Receiver` that existed when it was sent, so its messages must be `Clone`. `broadcast::channel(capacity)` makes a `Sender` and a `Receiver`; `sender.subscribe()` and `receiver.resubscribe()` make more, each hearing what's sent from then on. `send(message)` gives an `Err` when no receiver exists, and the message is gone. `recv().await` gives `Ok(message)`, or one of two errors from `tokio::sync::broadcast::error::RecvError`:

- `Closed`: every `Sender` has gone and this receiver has heard everything.
- `Lagged(n)`: the channel keeps only `capacity` messages, rounded up to a power of two, for receivers that haven't read them yet. When it's full, the oldest is overwritten. A receiver that falls that far behind gets `Lagged(n)`, with `n` the number of messages it missed, and its next `recv` carries on from the oldest message still kept. It isn't closed: it has lost messages, and it's told.

On a weather station:

```rust
use tokio::sync::{broadcast, watch};

let (temperature, mut reading) = watch::channel(12.0_f64);
let (alerts, mut listener) = broadcast::channel::<String>(16);

temperature.send_replace(14.5);
temperature.send_replace(15.0);
assert_eq!(*reading.borrow_and_update(), 15.0);   // 14.5 is gone
reading.wait_for(|t| *t > 20.0).await?;           // waits for a warm afternoon

let _ = alerts.send("frost tonight".to_string());   // Err only if nobody is listening
match listener.recv().await {
    Ok(alert) => println!("{alert}"),
    Err(broadcast::error::RecvError::Lagged(missed)) => println!("missed {missed}"),
    Err(broadcast::error::RecvError::Closed) => println!("station closed"),
}
```

Give the kitchen a board and announcements:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Announcement {
    Ready { ticket: u32, dish: Dish },
    SoldOut(Dish),
}

impl Kitchen {
    pub fn now_serving(&self) -> watch::Receiver<u32>
    pub fn announcements(&self) -> broadcast::Receiver<Announcement>
}

pub async fn wait_for_ticket(board: &mut watch::Receiver<u32>, ticket: u32) -> Result<(), OrderError>
```

- The board shows 0 until the first order comes out, then the ticket of each order as it comes out of the fryer.
- The kitchen announces `Ready` for each order as it comes out of the fryer, and `SoldOut` the moment the last portion of a dish goes in. The announcements channel keeps the last 4 for a listener that hasn't read them.
- With nobody watching the board or listening, the kitchen carries on as before.
- `wait_for_ticket` returns `Ok(())` once the board shows `ticket` or a later one, at once if it already does, and `Err(OrderError::Closed)` if the kitchen goes before the board gets there.

`now_serving` and `announcements` work before `run` starts: the tests take the board and a listener from the kitchen, and then spawn `run`, as in stretch 1. Without `Clone` on `Announcement`, the kitchen's code stops with **E0277** "the trait bound `Announcement: Clone` is not satisfied". Until the new items exist, the tests stop with **E0432** "unresolved imports `l9_chip_shop::wait_for_ticket`, `l9_chip_shop::Announcement`".

<!-- stage: stretch3 -->
Now the whole shop, opened in the morning and closed at night:

```rust
pub struct Shop { /* your fields */ }

impl Shop {
    pub fn open(queue: usize, stock: HashMap<Dish, u32>) -> Shop
    pub fn till(&self) -> Till
    pub fn now_serving(&self) -> watch::Receiver<u32>
    pub fn announcements(&self) -> broadcast::Receiver<Announcement>
    pub async fn close(self) -> Vec<Cooked>
}

impl Kitchen {
    pub async fn run(self, requests: mpsc::Receiver<Request>) -> Vec<Cooked>    // was ()
}
```

- `open` makes the order line, with room for `queue` requests, and starts the kitchen on a task of its own.
- `till` gives another till for the counter, as many as anyone wants.
- `now_serving` and `announcements` work at any time the shop is open. The `Kitchen` has moved into its task by then, so keep what you need to make more: a `watch::Receiver` can be cloned, and a `broadcast::Receiver` resubscribed.
- `run` now gives back every order it cooked, in the order they came out.
- `close` is closing time. The shop takes no more orders of its own, but it doesn't throw anyone out: every order already in the queue is cooked, and a till that's still in a customer's hand can still order, until it's dropped. Once every till has gone and the queue is empty, the kitchen stops, and `close` gives back everything cooked today.
- When the kitchen stops, the board and the announcements close with it: `wait_for_ticket` for a ticket that never came gives `Err(OrderError::Closed)`, and a listener hears what's left and then `RecvError::Closed`.

Nothing tells the kitchen it's closing time but the channel. Its loop ends when `recv` gives `None`, and that only happens once every `Sender` has been dropped, including any you've kept yourself. One left alive anywhere, in a field, in a variable that lives to the end of a function, and the kitchen waits for ever. The tests wait for `close` with an hour's limit, and fail with "still waiting after an hour for close()" and a reminder of what keeps a channel open. After closing, they also count the tasks still alive on the runtime, as Launderette's did: the kitchen's task should have finished.

Until `Shop` exists, the stage's tests stop with **E0432** "unresolved import `l9_chip_shop::Shop`".
