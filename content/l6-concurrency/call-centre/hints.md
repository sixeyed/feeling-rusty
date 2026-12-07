<!-- stage: core -->
The compiler isn't objecting to the price list; it's objecting to the pointer the price list sits behind. What does that pointer keep next to the list, and what would happen to it if two operators' threads cloned and dropped their handles at the same moment?

---

`std::sync::Arc` is `Rc` with its counts changed atomically, so it may cross to another thread. Its `new`, `clone`, `strong_count` and `ptr_eq` work as `Rc`'s do, and a `PriceList` is fine to share between threads.

---

Every `Rc` in `lib.rs` becomes the thread-safe pointer: the `use` line, the two signatures that take or return one, and the call in `desks` that hands out a handle. The closure in `answer_calls` and `quote` don't change.

<!-- stage: stretch1 -->
The first errors are about `go_on_shift` alone: `spawn` asks things of its closure that `A` doesn't promise yet, and `go_on_shift` can't know what type it will be given. Once that's settled, which type did each test try to send, and what is that type made of?

---

`Send` and `'static` go in a type parameter's bound as traits do, joined with `+`, and the compiler's two helps for `go_on_shift` are right. In the chain of "required because it appears within the type" notes, the last type named is the field's type that isn't `Send`; an `Rc` never is, and `Arc` is whenever what it points at is `Send` and `Sync`.

---

Two places change. `go_on_shift`'s bounds on `A`, as the helps say. And `Desk`'s `script` field, which the chain ends at, along with the lines in `staff` that make the script and hand it to each desk. Leave the bound alone when the tests' errors point at it.

<!-- stage: stretch2 -->
Each operator's thread only ever adds to the floor's tally, and nobody reads the tally until every thread has finished. Does it have to be one value that the threads share while they run?

---

A thread's closure can return a value, and `join` hands it to the calling thread, as `bake` in Pizza ovens handed back its pizzas. A tuple carries two things at once. `entry(...).or_insert(0)` adds into a `HashMap` tally on whichever thread it runs.

---

In `run_shift`, the tally moves inside the closure: each thread starts one of its own and hands it back through its handle, alongside its quotes, so the handles' type changes. The adding-up happens in the loop over the handles, on the calling thread, and `floor` goes.

<!-- stage: stretch3 -->
`price_queues` joins every thread before it returns, so nothing the threads borrow can go away while they run. `thread::spawn` can't see that. Is there a way to start threads that can?

---

`std::thread::scope` calls its closure with a scope, and a thread started with that scope's `spawn` may borrow anything that outlives the `scope` call. `scope` doesn't return until all of its threads have finished, and it returns whatever its closure returns.

---

The body of `price_queues` goes inside one `thread::scope` call, written that way, and `thread::spawn` becomes the scope's `spawn`. The handles have to be joined inside the scope, since they can't leave it. The signature and the work each thread does stay as they are.
