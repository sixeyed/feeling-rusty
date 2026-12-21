<!-- stage: core -->
The note points at two lines: where a value is made, and an `.await` while it's still around. Nothing in `wash` sends that value anywhere. So why does the compiler care where it is when the wash is waiting?

---

The body of an `async fn` becomes a future, and anything still alive at an `.await` is stored inside it, because the code after the `.await` may need it. A future is `Send` only if everything it stores is, and an `Rc` never is. So either the value mustn't be alive at the `.await`, or it must be of a type that is `Send`.

---

The fix is in `wash`, on the line that makes `steps`, and wherever the receipt uses it. Ask what the `Rc` is sharing, and with whom: if nothing shares the list, it doesn't need a pointer at all. `take_booking` is right as it is.

<!-- stage: stretch1 -->
The error is about `pay`, but `cash_up` has the same shape and builds anyway, because nothing spawns it. In each function, what's still locked while it waits for the printer or for head office, and does it need to be?

---

A `MutexGuard` unlocks when it goes out of scope. The compiler counts a guard you've used as held until the end of the block it was declared in, so `drop(book)` before the `.await` doesn't satisfy it. A block, `{ ... }`, can end a scope wherever you like, and like any block it can give back a value.

---

In `pay`, the guard is only needed by the two lines that write to the ledger, and in `cash_up` by the lines that take the day's figures and start the new ledger. In each function, give those lines a scope of their own that has ended by the `.await`. Keep the `std::sync::Mutex` and the `#![deny]`.

<!-- stage: stretch2 -->
The attendant is a task on the same runtime as the gantry, and the runtime has one thread. While `gantry.wash` waits for the all-clear, what is that thread doing, and who is left to run the attendant?

---

A call that blocks belongs on a thread where blocking is all right. `tokio::task::spawn_blocking` hands a closure to the runtime's threads for blocking work, and its `JoinHandle` is awaited like a task's, which gives the runtime's thread back while you wait. The closure must own everything it uses.

---

The whole change is in `wash_in_gantry`. The call to `gantry.wash` moves into a closure for the blocking threads, which owns the gantry and the booking, and has to hand the gantry back along with the log. Decide what a `JoinError` from the handle should mean here, where the likely cause is a gantry that panicked part way through.

<!-- stage: stretch3 -->
Follow the lock in `CarWash::wash`. When is it taken, when is it let go, and what is everyone else who wants the yard doing in between?

---

A `tokio::sync::Mutex` guard can be held across an `.await`, but that doesn't mean it should be. The less time a lock is held, the less everyone else waits: hold it while you read or change the yard, never while you wait for something else. Anything you need from the yard later, copy into a local first.

---

In `CarWash::wash`, the lock is taken once and held through the call to the core's `wash`. That call should run with no lock held. The work before it and the work after it each take the yard briefly, and the ticket is the only thing that has to be carried from one to the other.
