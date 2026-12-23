<!-- stage: core -->
Launderette's walkthrough said the compiler turns an `async fn` into a state machine, with a state for each `.await`. Each state has to store whatever the code after that `.await` will still use. In the starter, `steps` is used after every `sleep(...).await`, to get the next step and then to write the receipt, so the `Rc<Vec<Step>>` is part of `wash`'s future while it waits. A future is `Send` only if everything it stores is, and an `Rc` never is.

That's why the error appears at `take_booking` and not at `wash`. A future that isn't `Send` is perfectly legal: you can `.await` it from another future on the same task. What's refused is handing it to `tokio::spawn`, whose signature asks for `Send` because the runtime may poll the task on a different thread after each `.await`.

Nothing shares the list of steps, so it needs no pointer:

```rust
pub async fn wash(booking: Booking) -> Receipt {
    let started = Instant::now();
    let steps = booking.programme.steps();
    for step in &steps {
        sleep(step.duration()).await;
    }
    Receipt {
        plate: booking.plate,
        pence: booking.programme.price(),
        steps,
        started,
        finished: Instant::now(),
    }
}
```

`Arc::new` in place of `Rc::new` builds too, since an `Arc<Vec<Step>>` is `Send`, but it's a shared pointer to something nobody shares. The other way out is to make sure the non-`Send` value is gone before the first `.await`, by keeping it inside a block that ends there. That's the shape of the next stage's fix.

The note is the part to read. "has type `Rc<Vec<Step>>` which is not `Send`" names the value, and "await occurs here, with `steps` maybe used later" names the moment it's held. In a bigger function, that's the line to look at, however far it is from the `spawn`.

tokio can run futures that aren't `Send`: `tokio::task::spawn_local` doesn't ask for it, and keeps the task on the thread that spawned it. It only works inside a `tokio::task::LocalSet` or on a `LocalRuntime`, and panics anywhere else, so it's for code that's built around one, not a way to quiet this error.

<!-- stage: stretch1 -->
`pay` only needs the ledger for two lines, so the guard gets a block of its own that ends before the printer:

```rust
async fn pay(ledger: &Mutex<Ledger>, receipt: &Receipt) {
    {
        let mut book = ledger.lock().unwrap();
        book.pence += receipt.pence;
        book.paid.push(receipt.plate.clone());
    }
    print_receipt(receipt).await;
}

pub async fn cash_up(ledger: &Mutex<Ledger>) -> DayReport {
    let report = {
        let mut book = ledger.lock().unwrap();
        let day = std::mem::take(&mut *book);
        DayReport { cars: day.paid.len(), pence: day.pence }
    };
    send_to_head_office(&report).await;
    report
}
```

In `cash_up`, the block is an expression, so the report comes out of it and the guard doesn't. `std::mem::take` swaps a `Default` value in and hands back the old one, which starts the new ledger and gives you the old day's figures in one step.

Why not `drop(book)` before the `.await`? It unlocks the ledger, but the compiler's check is conservative: once a guard has been borrowed, and `book.pence += ...` borrows it through `DerefMut`, it counts as held until the end of its scope, whatever happens to it in between. A block is the dependable way to say "this ends here".

`cash_up` built all along, because nothing spawns it, and it's the more dangerous of the two. Picture two tasks on a current-thread runtime: one holds the ledger's guard across the five minutes to head office, and the other calls `lock()`. A `std::sync::Mutex` blocks the thread, which is the only thread, so the task holding the guard can never run again to release it. That's a deadlock with no error. Clippy's `await_holding_lock` finds it in the source, which is why the crate denies it.

When a lock really must be held across an `.await`, as with one modem shared by several tasks, `tokio::sync::Mutex` is built for it: waiting for it gives the thread back, and its guard is `Send`. For plain data like a ledger, tokio's own documentation recommends the standard library's mutex, locked briefly, as here.

<!-- stage: stretch2 -->
A current-thread runtime runs every task on one thread, taking turns at each `.await`. `Gantry::wash` never reaches an `.await`. It sits in `all_clear`, waiting for the attendant, and the attendant is a task that needs that same thread to run. So nothing moves, and nothing ever will: the test's two-second limit is the only way out.

`spawn_blocking` moves the call to a thread where waiting is all right:

```rust
pub async fn wash_in_gantry(mut gantry: Gantry, booking: Booking) -> (Gantry, GantryLog) {
    tokio::task::spawn_blocking(move || {
        let log = gantry.wash(&booking);
        (gantry, log)
    })
    .await
    .expect("the gantry stopped part way through a wash")
}
```

The closure owns the gantry and the booking, since it runs on another thread for as long as it likes, and hands the gantry back in a tuple with the log. Awaiting the `JoinHandle` gives the runtime's thread back to the attendant while the gantry works. The handle gives `Err(JoinError)` if the closure panicked, or if the runtime shut down before it started. Here either is a bug, so `expect` passes it on. `std::panic::resume_unwind(error.into_panic())` would re-raise the gantry's own panic instead.

The blocking threads are a pool the runtime manages, up to 512 by default, and they inherit the runtime's context, which is how a test can tell. `std::thread::spawn` with a `oneshot` to carry the answer back works too, but the runtime knows nothing about that thread. tokio's documentation draws the line: `spawn_blocking` for blocking work that finishes, a thread of your own for work that runs for the life of the program. Two cautions come with it. `abort` can't stop a blocking task once it has started, and a runtime that's shutting down waits for every one that has.

On a multi-thread runtime the starter would have seemed to work, with the attendant on another worker. It would only be using up a worker, and enough blocked gantries would stall the lot. `block_in_place` is the multi-thread runtime's other answer: it hands the worker's other tasks to another thread and blocks where it stands. It needs tokio's `rt-multi-thread` feature, and panics if it's called on a current-thread runtime.

<!-- stage: stretch3 -->
The starter took the yard's lock, handed out the ticket, and then held the guard right through the 17-minute wash. A `tokio::sync::Mutex` guard is allowed to cross an `.await`, so it built, and every other booking, and every look at the yard, queued behind it. tokio's mutex is fair, first come first served, so the queue was orderly, one car at a time.

The fix takes the lock twice, briefly, with the wash in between:

```rust
pub async fn wash(&self, booking: Booking) -> (u32, Receipt) {
    let ticket = {
        let mut yard = self.yard.lock().await;
        yard.last_ticket += 1;
        let ticket = yard.last_ticket;
        yard.in_the_wash.push((ticket, booking.plate.clone()));
        ticket
    };

    let receipt = wash(booking).await;

    let mut yard = self.yard.lock().await;
    yard.in_the_wash.retain(|(t, _)| *t != ticket);
    yard.takings += receipt.pence;
    yard.finished.push(Finished { ticket, plate: receipt.plate.clone() });
    (ticket, receipt)
}
```

The ticket is all that has to survive from the first section to the second, so it's copied out. Between the two, other bookings change the yard freely, so the second section mustn't assume anything it saw in the first still holds. It finds the car by its ticket rather than by its place in the list, and it adds to the takings rather than writing a total worked out earlier.

That's the habit to take away: work out what the critical section needs, copy it in or out, and let go before anything slow. Recording the car as finished in the first section and skipping the second would hold the lock just as briefly, but the yard would say the car was done and paid for while it was still being washed, which is the bug a test catches at ten minutes.

Now that no guard is held across an `.await`, a `std::sync::Mutex` would do the same job a little more cheaply, and tokio's documentation would choose it for data like this. The tests can't tell the two apart; either is right.
