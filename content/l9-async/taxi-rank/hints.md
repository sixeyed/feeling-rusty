<!-- stage: core -->
The starter only finds out that it waited too long once `next_taxi` has finished. What happens when no taxi ever comes? The limit has to be on the waiting itself, not a check afterwards.

---

`tokio::time::timeout` puts a deadline on a future. When the time runs out it stops waiting and drops the future, and a dropped `next_taxi` hasn't taken anything from the rank. The `Ok` or `Err` it gives lines up with the `Some` or `None` you return.

---

In `wait_for_taxi`, the `Instant` and the check after the await both go. The call to `next_taxi` becomes the future you hand to the time limit, and `Result` has a method that turns its answer into the `Option` the function returns.

<!-- stage: stretch1 -->
Three things can end a booking: a taxi, a cancel and the end of the customer's patience. The starter waits for them one after another. What would it take to wait for all three at once and act on whichever happens first?

---

`tokio::select!` races futures against each other, runs the branch of the first to finish, and drops the others. A `oneshot::Receiver` is a future, and so is `tokio::time::sleep`. A dropped `next_taxi` leaves every taxi on the rank, which is just what a cancelled booking should do.

---

In `book`, the call to `wait_for_taxi`, the `try_recv` and putting the taxi back all go: the body becomes one `select!`, with a branch for each way a booking can end, each giving its `Outcome`. For the cancel branch, think about which pattern matches a hang-up as well as a send.

<!-- stage: stretch2 -->
Follow Bea's name. `take_call` reads it and then waits for her pickup. When the taxi comes in at 20 seconds, which branch of the `select!` wins, and what happens to the `take_call` future, and to everything inside it?

---

A future that loses a `select!` race is dropped, and its local variables go with it. `take_call` awaits twice and holds the first message in between, so it isn't cancel safe; `mpsc::Receiver::recv` on its own is. Anything that has to survive a lost race must live outside the future that might be dropped.

---

In `dispatch`, the phone branch should await something that can be dropped safely, and the half-finished call, a name still waiting for its pickup, moves out of the future into a variable the loop owns, declared before it. `take_call` has no job left after that.

<!-- stage: stretch3 -->
There are two problems. A booking task has to notice a cancel while it's still waiting, not after. And a customer's token has to hear the office shut down without being able to shut it.

---

`cancelled()` is a future, so it can be a `select!` branch, just like the cancel in stretch 1. `child_token()` makes a token that's cancelled along with its parent, but whose own `cancel()` doesn't reach the parent.

---

Both fixes are in `book`. One is where the customer's token is made from the office's. The other is the spawned task's body, which should wait on the booking's token at the same time as the taxi and the patience, rather than reading it afterwards. `finish` is fine as it is.
