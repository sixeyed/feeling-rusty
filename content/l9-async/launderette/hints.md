<!-- stage: core -->
`wash` has three outcomes, and the order it decides them in matters: an empty load is a bug, found before anything else happens, and the wash's start time is read once it's running. For `wash_in_turn`, think about what one machine means for when each wash may begin.

---

`assert!` takes a message with format arguments, as `panic!` does. `tokio::time::sleep(duration).await` waits on tokio's clock, and a `Duration` divides by a whole number with `/`. `tokio::time::Instant::now()`, read inside an `async fn`, is read when that line runs, which is once the function's future is first awaited, not when the function is called.

---

In `wash`, `started` is read after the check and before any sleeping, and the off-balance load leaves early, after its own, shorter sleep. `wash_in_turn` is the plainest loop you can write: what makes it one machine rather than several is where the `.await` goes.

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

In `wash_on_tasks`, nothing may be awaited until every task has been spawned, so the handles have to be kept somewhere first. Put the panic handling in a small private function that turns a `JoinError` into a `WashError`: stretch 3 needs it too, and the downcasting is the fiddly part, with two types to try before you give up and say the wash crashed.

<!-- stage: stretch3 -->
The `JoinSet` does most of the work. The questions are what to do with each kind of result `join_next` hands back, and what `close` should leave behind in the set.

---

`JoinSet::spawn`, `join_next`, `abort_all` and `JoinError::is_cancelled`. `JoinSet` implements `Default`, so `#[derive(Default)]` on `Launderette` gives `new` an easy body.

---

`next_finished` can't hand back whatever `join_next` gives, because one kind of `Err` isn't an answer the caller wants: it needs a loop that only ends on a result worth handing back, or on `None`, and stretch 2's function for crashes. In `close`, choose the method that stops the tasks without throwing away results that are already in.
