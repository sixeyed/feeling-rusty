<!-- stage: core -->
Each window's own results look right, and two windows were both sold B2, yet the caller's plan has no tickets at all. If every window's sales went into a plan, how many plans are there once the windows open, and which one did the caller keep?

---

`Arc::new` and `Mutex::new` always make something new: a new allocation, a new lock around a new value. Calling `clone` through a guard copies the value behind it, not the lock. Sharing one value between threads is a new `Arc` handle on the same allocation, which is what `Arc::clone` gives, as in Call centre.

---

The fix is in `serve`, in the line inside the `map` closure that makes each window's `plan` before the thread is spawned. At the moment it copies the caller's plan into a new mutex; give each window a new handle on the caller's own mutex instead. `sell` and the thread's closure can stay as they are.

<!-- stage: stretch1 -->
Every look at the plan and every change to it in the starter happens under the lock, and A1 still goes twice. Between the moment Ada's window learns that A1 is free and the moment it issues her ticket, what is there to stop another window?

---

A `Mutex` protects a value for as long as one guard lives; it knows nothing about the steps you take between one `lock` and the next. A decision taken under one guard ("A1 is free") is out of date as soon as that guard is dropped. A guard kept in a variable lasts to the end of its block; one used in a single expression lasts to the end of the statement.

---

The fix is in `sell_best_available` in `src/stretch1.rs`. Find the seat and issue the ticket through the same guard, so the lock is held from the first to the last, with `between` still called where it is. The guard has to be one the function can change the plan through.

<!-- stage: stretch2 -->
The jam panicked on another thread, and that thread is gone, so nobody holds the lock any more. Why does the next `lock()` hand back an `Err` all the same, and what is inside that `Err`?

---

The mutex is poisoned: a thread panicked while it held a guard, so every `lock()` since returns `Err(PoisonError)`, and the error's `into_inner()` hands over the guard anyway. Whether to take it depends on one question: could a thread that panicked while holding the guard have left a `SeatingPlan` half-changed, given that its fields are private and its methods are all it can use?

---

Two functions lock the plan: `sell` in `src/lib.rs`, which `serve` sells through, and `sell_best_available` in `src/stretch1.rs`. Every `SeatingPlan` method either finishes or changes nothing, so in each, replace the `unwrap` after `lock()` with something that takes the guard out of the error instead of panicking. The brief shows two ways to write it.

<!-- stage: stretch3 -->
In the starter, the first window to look holds the whole plan, and the second waits outside, though neither of them changes a thing. Which of `BoxOffice`'s methods change the plan, and which only look at it?

---

`std::sync::RwLock` lets any number of threads hold a read guard at once, or one thread hold a write guard alone. A read guard derefs only to `&SeatingPlan`, so if a method that changes the plan asks for the wrong kind, the compiler says so.

---

Three places in `src/stretch3.rs`: the field's type, with `new` and the import; `with_plan`, which only looks, and which `is_free` and `seats_left` go through; and `sell`, which issues tickets. In `with_plan`, `look` runs on the plan itself while the guard is held, not on a copy.
