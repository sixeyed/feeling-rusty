<!-- stage: core -->
Read the brief's rules for `wash` as three possible endings, and ask of each what has to be known, and when. For `wash_in_turn`, think about what one machine means for when each wash may begin.

---

`assert!` takes a message with format arguments, as `panic!` does. `tokio::time::sleep(duration).await` waits on tokio's clock, and a `Duration` divides by a whole number with `/`. `tokio::time::Instant::now()`, read inside an `async fn`, is read when that line runs, which is once the function's future is first awaited, not when the function is called.

---

`wash` is ordinary code with `.await` on each wait, and the thing to get right is which clock each time is read from. In `wash_in_turn`, the loop is the plainest you can write: what makes it one machine rather than several is where the `.await` goes.

<!-- stage: stretch1 -->
Neither function should finish one wash before it starts the other. Both futures need to exist, not yet awaited, and be handed over together to something that waits on both.

---

`tokio::join!` gives back a tuple of every output; `tokio::try_join!` gives back a `Result` holding a tuple, and drops the futures still running at the first `Err`. Both take the futures themselves, so the calls to `wash` go inside the macro without `.await`.

---

`wash_side_by_side` and `wash_both` each want the macro whose output already has the function's return type, so neither needs an `.await` or a `?` of its own. If `wash_both` won't compile, compare the error type each future gives with the one the function returns.

<!-- stage: stretch2 -->
Two jobs: start every wash before waiting for any of them, then wait for them in the order of the loads. And think about what each task owns, since a task can't borrow from `loads`.

---

`tokio::spawn` with an `async move` block that owns its own clone of the load; `JoinHandle`s kept in a `Vec`; and for the panics, `JoinError::is_panic` and `into_panic`, then `downcast` on the box it gives you.

---

The work is in `wash_on_tasks`, and the timing test is the one to watch: if the washes start one after another, look at when each handle is awaited. For the message, the brief's downcast sketch is the place to start, and stretch 3 will want the same conversion, so it's worth keeping out of the loop.

<!-- stage: stretch3 -->
The `JoinSet` does most of the work. The questions are what to do with each kind of result `join_next` hands back, and what `close` should leave behind in the set.

---

`JoinSet::spawn`, `join_next`, `abort_all` and `JoinError::is_cancelled`. `JoinSet` implements `Default`, so `#[derive(Default)]` on `Launderette` gives `new` an easy body.

---

In `next_finished`, look at the brief's list of `JoinSet` methods again, at what `join_next` gives back for a task that `close` stopped, and at what the brief says the caller should see for one. In `close`, look at which of the methods leaves already finished results in the set.
