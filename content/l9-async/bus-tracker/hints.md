<!-- stage: core -->
`replay` already does what `track` has to, for a list. What changes when each report has to be waited for, and how do you tell the difference between "nothing yet" and "no more, ever"?

---

`tokio_stream::StreamExt::next` gives a future of an `Option`, and `None` only comes once the stream has ended. `tokio_stream::wrappers::ReceiverStream` turns an `mpsc::Receiver` into a stream. A `while let` loop can end early with `return`, just as a `for` loop can.

---

`positions` needs only the wrapper from hint 2. For `track`, look at `replay` in `src/board.rs`: its shape carries over, with its loop changed for one that awaits. In `first_sighting`, the thing to get right is where the function gives its answer: of its two answers, only one has to wait for the stream to end.

<!-- stage: stretch1 -->
Picture the reports flowing through a pipeline from the two depots to the controller. Which step joins the two feeds, which ends the flow, which drops reports and which changes their type? And does it matter in which order the reports meet them?

---

`merge`, `take_while`, `filter` and `map` from `tokio_stream::StreamExt`, each taking a plain closure. `take_while` is the only one that can end a stream whose depots never close. A `From<Position>` impl for `Late` lets `map` take `Late::from`.

---

`late_buses` is one expression, a chain of adapters on `north`. The brief's rules settle the order: an on-time report after the shift has to end the alerts, so think about whether the step that ends the stream sees reports before or after the step that drops them, and whether it should see one depot's reports or both.

<!-- stage: stretch2 -->
Each report has to become a piece of work that hasn't started yet, and something has to decide how many of those run at once and hand back each result as it's ready.

---

`futures::StreamExt::map` can turn each report into a future, and `buffer_unordered(limit)` runs those futures. An `async move` block can own the report and await the lookup, so the sighting comes out with both. Put this stage in a module that imports only `futures::StreamExt`, so the two crates' traits don't clash.

---

`with_routes` is a short chain on `positions`. The work is in the closure you pass to `map`: call `lookup` there, outside the async block, since a closure that's only `FnMut` can't be moved into every future, and let the block own what it needs to build the `Sighting`.

<!-- stage: stretch3 -->
Write the trait as the brief shows first, and get `track_feed` working. Then read what the compiler says about `spawn_tracker`, and ask what the trait promises about a feed you've never seen.

---

`async fn` in a trait is the same as `fn` returning `impl Future<Output = ..>`, and the written-out form can say `+ Send`. That's a promise every `impl` has to keep, and the compiler checks it there, while an `impl` can still write the method as `async fn`. The notes under the compiler's error about `spawn_tracker` show which `.await` in `track_feed` stops its future being `Send`, and which method's future that is.

---

The fix is in the trait's declaration of `next_position`, and `spawn_tracker` and `track_feed` stay as they are. For the `impl` on `mpsc::Receiver<Position>`, look at what the receiver already has for waiting on a message; the `impl` can be an `async fn` whichever way the trait declares the method.
