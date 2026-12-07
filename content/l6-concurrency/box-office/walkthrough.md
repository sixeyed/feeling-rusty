<!-- stage: core -->
The starter gave each window this:

```rust
let plan = Arc::new(Mutex::new(plan.lock().unwrap().clone()));
```

`plan.lock().unwrap()` is a `MutexGuard<SeatingPlan>`. A guard has no `clone` of its own, so method lookup went through its `Deref` and found `SeatingPlan::clone`: every seat and ticket was copied. The guard was a temporary, dropped at the end of the statement. Then `Mutex::new` and `Arc::new` put the copy in a lock and an allocation of their own, with a count of 1. It's Band practice's bug again, with threads: each window had an `Arc`, and nobody was sharing. Each window's results were right for its own copy, which is why two windows could both sell B2, and the caller's plan never saw a sale.

The fix is a new handle on the caller's mutex:

```rust
pub fn serve(
    plan: &Arc<Mutex<SeatingPlan>>,
    windows: Vec<Vec<Ticket>>,
) -> Vec<Vec<Result<(), SaleError>>> {
    let handles: Vec<JoinHandle<Vec<Result<(), SaleError>>>> = windows
        .into_iter()
        .map(|queue| {
            let plan = Arc::clone(plan);
            thread::spawn(move || queue.into_iter().map(|ticket| sell(&plan, ticket)).collect())
        })
        .collect();
    handles
        .into_iter()
        .map(|handle| handle.join().expect("a window's thread panicked"))
        .collect()
}
```

Each part of `Arc<Mutex<SeatingPlan>>` does one job. The `Arc` lets every window keep the plan, and the `Mutex` lets them change it, one at a time. `Mutex<T>` is `Sync` when `T` is `Send`, because the lock makes sure only one thread at a time can reach the `T`. So the `Arc` can be sent to a thread, where Call centre's `Arc<RefCell<...>>` couldn't.

In `sell`, the guard `seats` holds the lock from the checks to the `issue`, and it's dropped when the function returns, by either `return`. So no window can sell B2 between another window's check and its sale, and whichever window locks first gets B2. The windows take turns at the plan once per ticket, because `sell` locks once per ticket. Locking once at the top of a window's thread and selling its whole queue under that guard would pass the tests too, but each window would wait for another's whole queue.

`plan.clone()` would also have worked here, since `plan` is an `&Arc` and it clones the `Arc`; write `Arc::clone(plan)` so nobody has to check which `clone` it is, after a starter where the other one was the bug. `thread::scope` would work too, borrowing the caller's mutex for the length of the call, as Call centre's stretch 3 did.

<!-- stage: stretch1 -->
The starter took the lock twice:

```rust
let seat = plan.lock().unwrap().best_available().ok_or(SaleError::SoldOut)?;
between();
plan.lock().unwrap().issue(Ticket::new(&seat, buyer));
```

Each guard was a temporary, dropped at the end of its statement. Between the two statements the plan was unlocked, and "A1 is free" was already old news: Bo's window could lock the plan, find A1 free too, and issue it. Then Ada's window came back and issued A1 again. The tests opened that gap every time; in a real box office it opens now and then, which is worse, because it'd pass every test you ran.

This is the lesson of the stage: **a `Mutex` protects data, not a sequence of steps.** Every access was locked, and the program still broke its own rule, because the rule ("never two tickets for one seat") is about a check and the action it decides, and those were under two different guards. That's a *race condition* in the logic: the outcome depends on which thread gets there first. It isn't a data race, two threads touching the same memory at once with nothing to order them, which safe Rust doesn't compile. The fix is one guard from the check to the act:

```rust
pub fn sell_best_available(
    plan: &Mutex<SeatingPlan>,
    buyer: &str,
    between: impl Fn(),
) -> Result<String, SaleError> {
    let mut seats = plan.lock().unwrap();
    let seat = seats.best_available().ok_or(SaleError::SoldOut)?;
    between();
    seats.issue(Ticket::new(&seat, buyer));
    Ok(seat)
}
```

Now Bo's window waits at `lock()` until Ada's sale is done, then finds A2. The `?` returns with the guard dropped, so a sold-out answer unlocks too.

Three fixes that look right aren't. Finding the seat under one lock and then selling it with core's `sell` under another refuses the second window with `AlreadySold` while A2 sits empty: still two locks, failing safe but wrong. Calling `plan.lock()` again while `seats` is alive waits for ever, as the tests said, because this thread holds the guard it's waiting for. Moving the second `lock()` above `between`, so a guard is held while the hook runs, passes the tests and is still two locks: the seat is found under one guard and issued under another, and the gap between them is one the tests can't reach, because `between` is the only place they can send Bo in.

Holding the lock longer is the price. If something slow, a card payment, had to happen in the middle, the usual design is to mark the seat as held under the lock, let go for the payment, and lock again to confirm or release it. Taking two different locks at once is where real care is needed; Canal lock is about that.

<!-- stage: stretch2 -->
Both functions that lock the plan take the guard out of a poisoned lock instead of panicking:

```rust
use std::sync::{Arc, Mutex, PoisonError};

pub fn sell(plan: &Mutex<SeatingPlan>, ticket: Ticket) -> Result<(), SaleError> {
    let mut seats = plan.lock().unwrap_or_else(PoisonError::into_inner);
    // ... as before
}

// src/stretch1.rs, sell_best_available
let mut seats = plan.lock().unwrap_or_else(PoisonError::into_inner);
```

`lock()` returns a `LockResult<MutexGuard<T>>`, which is `Result<MutexGuard<T>, PoisonError<MutexGuard<T>>>`. When a guard is dropped while its thread is panicking, it marks the mutex poisoned before unlocking it, and from then on every `lock()` gives `Err`, with the guard inside. `unwrap_or_else` calls `PoisonError::into_inner` only for an `Err`, and both arms end up with the guard.

Poisoning is a warning, not a verdict: the standard library can't know what the panicking thread was in the middle of, so it tells whoever comes next and leaves the choice to them. Here the choice is safe. `SeatingPlan`'s fields are private, so a thread holding the guard can only call its methods, and each method either finishes or changes nothing: `issue` is one `push`, and a `push` that panics does so before it changes the `Vec`. So whatever a window was doing when it panicked, the plan is whole. Recovering is right.

It would be wrong if a holder could leave the value half-changed. A window that issued two tickets for a pair of seats under one guard, and panicked between them, would leave half a booking; a type with public fields could be left breaking its own rules. Then the safe thing is to pass the panic on with `unwrap()` or `expect("...")`, or to repair the data first. `Mutex::clear_poison` clears the mark, for when you've done that repair; `is_poisoned` asks.

`match plan.lock()` with an `Err(_)` arm that locks again waits for ever: the error is still alive for the whole `match`, and so is the guard inside it. A program built with `panic = "abort"` never poisons anything, since it stops at the first panic.

<!-- stage: stretch3 -->
The field becomes an `RwLock`, the method that only looks takes a read guard, and the one that sells takes a write guard:

```rust
pub struct BoxOffice {
    plan: RwLock<SeatingPlan>,
}

pub fn with_plan<R>(&self, look: impl FnOnce(&SeatingPlan) -> R) -> R {
    let plan = self.plan.read().unwrap_or_else(PoisonError::into_inner);
    look(&plan)
}

pub fn sell(&self, ticket: Ticket) -> Result<(), SaleError> {
    let mut plan = self.plan.write().unwrap_or_else(PoisonError::into_inner);
    // ... the checks and the issue, as before
}
```

`new` becomes `RwLock::new(plan)`, and `is_free` and `seats_left` were already built on `with_plan`. `RwLock<T>` is `Sync` when `T` is `Send` and `Sync`, because several threads can hold `&T` from it at once.

The tests had two readers each hold a read guard and wait, while holding it, to hear from the other. With a `Mutex`, or with `write()` in `with_plan`, the second couldn't get in until the first gave up. With `read()` both were in at once. The address check catches the other way to let readers past each other: cloning the plan under the lock and running `look` on the copy, which never blocks anyone and isn't the plan.

An `RwLock` isn't automatically faster. Each `read()` and `write()` does more bookkeeping than a `Mutex`'s `lock()`, and while one reader holds the lock, a writer waits for it. It pays off when readers are many, hold the lock for a while, and writers are rare. When every guard lasts a few instructions, as a box office's do, a `Mutex` is often as quick, and simpler. Which goes first when readers keep arriving and a writer is waiting is up to the platform: the standard library doesn't promise, and on some systems a steady stream of readers can keep a writer waiting a long time.

`RwLock` is to threads what `RefCell` is to one thread: the same rule, many readers or one writer, checked at run time. Where a `RefCell` would panic, an `RwLock` waits.
