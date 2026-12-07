<!-- stage: core -->
`bake` is ordinary code on one thread: the only thing it carries from one order to the next is the oven's clock. `fire_oven` has two threads in it, so work out which of its jobs belongs on which.

---

A `for` loop over `orders` itself hands you each `Order` by value, so its `pizza` can become the `Pizza`'s name without a copy. `thread::spawn` gives a `JoinHandle<Batch>` when its closure returns a `Batch`, and `join` gives the `Batch` back inside a `Result`. `thread::current().id()` is the id of whichever thread runs it.

---

In `bake`, the clock is a running total kept outside the loop, and the zero-tick check comes before the clock moves. In `fire_oven`, everything that goes into the `Batch`, the baking and the id alike, happens inside the closure you give `spawn`; the thread that called `fire_oven` only waits for it.

<!-- stage: stretch1 -->
The thread and the `RunningOven` both need the oven's name, and the thread may still be baking when `start_oven` has returned. Work out who owns which name.

---

`move` before a closure's bars makes it take everything it uses by value. `clone` gives you a second `String`, one you can give away. Ticket text is built with `format!`, one ticket per baked pizza.

---

In `start_oven`, the thread and the `RunningOven` can't both own the one `String`, so decide which of them gets a copy, and where in the function that copy has to be made. Nothing in `start_oven` joins: the handle goes into the struct as it is.

<!-- stage: stretch2 -->
Think about when each oven starts and when the caller first has to wait. If that first wait comes before the second oven has been started, the ovens are taking turns.

---

A `Vec<JoinHandle<Batch>>` can hold every oven's handle until you want them. `join` takes its handle by value, so `into_iter()` over that `Vec` hands them over one by one, in the order they went in. `ready` is `Copy`, and a `move` closure takes a copy of its own.

---

`bake_all` must not reach its first `join` until every oven has been spawned; `ready()` is called inside each oven's closure, not in the loop that spawns it.

<!-- stage: stretch3 -->
Nothing about starting the ovens changes. What changes is what you do with `join`'s answer when an oven's thread didn't finish.

---

`join`'s `Err` holds a `Box<dyn Any + Send>`, and `downcast_ref::<String>()` and `downcast_ref::<&str>()` ask whether it's one of the two kinds of panic message. `Result`'s `map_err` changes the `Err` side and leaves an `Ok` alone.

---

`bake_all_safely` starts its ovens as `bake_all` does, without `ready`. The difference is in the joining pass, where each `join`'s `Result` is kept instead of unwrapped, and only its `Err` is changed, into a `String`. Getting the message out of the payload is worth a small function of its own.
