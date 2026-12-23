<!-- stage: core -->
Each function is a thin layer over one end of a channel. Work out which end `Counter` holds and which `Fryer` holds, then look at what tokio's sending methods do when the queue is full and when the receiver has gone. The waiting for room is tokio's job, not yours.

---

`mpsc::channel(queue)` gives the two ends. `Sender::send` waits for room and `Sender::try_send` doesn't; their errors, `SendError` and `TrySendError`, each hold the message, so it can move into the matching `Refused` variant. `Receiver::recv` gives an `Option`, and `?` works on an `Option` in a function that returns one.

---

The places are the two structs' fields, `open`, the three methods and `frying_time`; most are a line or two once the fields are right. Spend the thought on `try_place`: tokio's error has two variants, each carrying the order, and each one has a counterpart in `Refused`, so the work is turning one enum into the other without losing the order.

<!-- stage: stretch1 -->
There are two sides. The kitchen's loop owns the stock and the ticket numbers and answers one request at a time; the till only sends. Think about what a request must carry so that its answer finds its way back to the customer who asked, and nobody else.

---

One `oneshot::channel()` for each order: its `Sender` travels in the `Request`, and the till keeps the `Receiver` and awaits it. `oneshot::Sender::send` gives an `Err` when the customer has stopped waiting, which isn't the kitchen's problem. `HashMap::get_mut` gives a `&mut u32` for changing a count of portions where it is.

---

In `Kitchen::run`, a `while let` over `recv` works through the requests, and a private async method on `&mut self` that takes a dish and gives back the `Result` to send keeps the loop short; nothing is ticketed or fried until the stock check has passed. In `Till::order`, there are two ways to find the kitchen gone, a failed send and a reply that never comes, and both become the same error.

<!-- stage: stretch2 -->
The board and the announcements both start in the kitchen, so the kitchen holds their sending ends, and readers are made from those. Decide which moments in cooking an order each one should hear about, and what should happen when nobody is listening.

---

`watch::Sender::subscribe` and `broadcast::Sender::subscribe` make receivers from the senders the kitchen keeps. Both kinds of `send` fail with nobody listening: `watch::Sender::send_replace` never does, and a broadcast that nobody hears can simply be let go. `watch::Receiver::wait_for` does most of `wait_for_ticket`.

---

Three places: `Kitchen::new`, the private method that cooks one order, and `wait_for_ticket`. In the cook method, think about the moment each channel exists for: the board cares about an order coming out of the fryer, while a sold-out notice is about the stock, not the fryer.

<!-- stage: stretch3 -->
`close` can't tell the kitchen anything directly: all the kitchen ever hears is its channel closing. Count the `Sender`s that still exist at the moment `close` starts waiting, and ask which of them belong to the shop itself.

---

`tokio::spawn` gives a `JoinHandle` whose output is whatever `run` returns, so `close` can await it. A value is dropped at the end of its scope, not when you stop using it. A struct pattern with `..` or `field: _` doesn't drop the fields it skips: they go with the rest of the value, at the end of the function.

---

The new `Vec` in `run` is the easy part; the fix that matters is in `close`. At the line where it awaits the kitchen's handle, list every `Sender<Request>` that still exists: the ones in customers' hands, and any the `Shop` itself still owns. The kitchen can't finish while that list has anything of the shop's on it.
