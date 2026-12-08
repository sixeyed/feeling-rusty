The Lantern Theatre sells tickets for tonight's show from several windows at once, and each window runs on a thread of its own. They all sell from one seating plan, and no seat may be sold twice. The library behind the windows gets the plan's rules right; what goes wrong is how the windows share it. The tests are right; the code is wrong.

<!-- stage: core -->
Call centre ended with a promise: an `Arc` lends out only `&T`, and when threads must change one shared value while they run, that takes a lock. This is the lock.

`std::sync::Mutex<T>` ("mutual exclusion") owns a value, and the only way to the value is to ask the mutex for it with `lock()`. If no other thread holds the lock, you get it at once; if one does, `lock()` waits until it lets go. What you get back is a `MutexGuard<T>`: it derefs to the value, as `&T` or `&mut T`, and the lock is held for as long as the guard lives. Dropping the guard unlocks the mutex. Here it is on one thread, on something that isn't a seating plan:

```rust
use std::sync::Mutex;

let queue = Mutex::new(vec!["Noor", "Sam"]);
{
    let mut waiting = queue.lock().unwrap();   // a MutexGuard<Vec<&str>>: the lock is held
    waiting.push("Ines");                      // the guard derefs to the Vec
}                                              // the guard is dropped here: unlocked
let length = queue.lock().unwrap().len();      // 3; this guard is a temporary, dropped at the end of the statement
```

`lock()` returns a `Result`, and stretch 2 is about its `Err`. Until then, `unwrap()` it.

You've met this shape before. A `MutexGuard` is to a `Mutex` what a `RefMut` is to a `RefCell`: a guard that gives you the value and gives it back when it's dropped. The difference is what happens when someone else has it. A second `borrow_mut` on a `RefCell` panics; a second `lock` on a `Mutex` waits. And a `Mutex<T>` is `Sync` whenever `T` is `Send`, so an `Arc<Mutex<T>>` can go to another thread, where Call centre's `Arc<RefCell<T>>` couldn't. Holding a guard while you do something slow makes every other thread that wants the lock wait for you, so keep the guard for as long as you need the value, and no longer.

`src/lib.rs` has the box office's types:

```rust
pub struct Ticket { pub seat: String, pub buyer: String }   // Ticket::new("B2", "Ada")

pub enum SaleError { NoSuchSeat, AlreadySold, SoldOut }

pub struct SeatingPlan                                     // fields private: the seats, the tickets issued
impl SeatingPlan {
    pub fn new(seats: &[&str]) -> SeatingPlan              // seats in the order the box office offers them
    pub fn has_seat(&self, seat: &str) -> bool
    pub fn is_free(&self, seat: &str) -> bool              // in the theatre, and nobody has a ticket for it
    pub fn best_available(&self) -> Option<String>         // the first free seat, in plan order
    pub fn seats_left(&self) -> usize
    pub fn issue(&mut self, ticket: Ticket)                // records the ticket; checks nothing
    pub fn tickets(&self) -> &[Ticket]                     // in the order issued
}
```

and two functions:

```rust
pub fn sell(plan: &Mutex<SeatingPlan>, ticket: Ticket) -> Result<(), SaleError>
pub fn serve(plan: &Arc<Mutex<SeatingPlan>>, windows: Vec<Vec<Ticket>>) -> Vec<Vec<Result<(), SaleError>>>
```

- `sell` issues the ticket if its seat is in the theatre and free: `Err(NoSuchSeat)` or `Err(AlreadySold)` if not.
- `serve` opens one window for each queue in `windows`. Each window sells its queue's tickets in order, with `sell`, on a thread of its own, from the caller's plan. It returns each window's results, in window order.

```rust
let plan = Arc::new(Mutex::new(SeatingPlan::new(&["A1", "A2", "B1", "B2"])));
serve(&plan, vec![vec![Ticket::new("A1", "Ada")], vec![Ticket::new("B2", "Bo"), Ticket::new("B2", "Cy")]])
// [[Ok(())], [Ok(()), Err(AlreadySold)]]
plan.lock().unwrap().tickets().len()   // 2: both windows' sales are in the caller's plan
```

Run the tests and four of the five fail, every time: when the windows close, the caller's plan has none of their tickets, and two windows that both ask for B2 are both sold it. Find where each window's plan comes from, and make every window sell from the caller's. Keep `serve`'s signature: the tests share the plan as an `Arc<Mutex<SeatingPlan>>`.

If you hand the thread `plan` itself, the `&Arc` that `serve` was lent, you get **E0521** "borrowed data escapes outside of function", with "`plan` is only valid in the function body", "`plan` escapes the function body here" and "argument requires that `'1` must outlive `'static`": the thread needs an `Arc` of its own.

Every test in this challenge runs the box office on a thread of its own and waits up to two seconds for it, so code that waits for ever fails quickly. If it hasn't finished by then, the test fails with "still waiting after 2 seconds for ...: is something deadlocked?" If it panics, the test fails with "the thread running ... panicked before answering", and the panic's own message is above it in the test's output.

<!-- stage: stretch1 -->
Not every customer has a seat in mind. Most say "the best you've got". The code is in `src/stretch1.rs`, which isn't part of the library yet. Add this line to `src/lib.rs`:

```rust
pub mod stretch1;
```

It compiles. It adds one function:

```rust
pub fn sell_best_available(plan: &Mutex<SeatingPlan>, buyer: &str, between: impl Fn()) -> Result<String, SaleError>
```

- It sells `buyer` the best seat still free, the plan's `best_available`, and returns its name. If every seat is sold, it's `Err(SaleError::SoldOut)` and nothing is issued.
- `between` is a hook the tests use. `sell_best_available` calls it once, after the seat is found and before the ticket is issued. Keep calling it between finding the seat and issuing the ticket; the tests rely on it being there. Outside the tests it's a closure that does nothing: `sell_best_available(&plan, "Ada", || {})`.

```rust
let plan = Mutex::new(SeatingPlan::new(&["A1", "A2"]));
sell_best_available(&plan, "Ada", || {})   // Ok("A1")
sell_best_available(&plan, "Bo", || {})    // Ok("A2")
sell_best_available(&plan, "Cy", || {})    // Err(SoldOut)
```

Three tests use `between` to send a second customer. Ada asks for the best seat at one window, on a thread of her own. When her sale calls `between`, the test sends Bo to a second window, on another thread, to ask for the best seat too. The test checks the plan with `try_lock`, which takes the lock only if nobody holds it and never waits. If it can take the lock, Bo's whole sale happens there and then, before Ada's ticket is issued. If it can't, Bo waits for the lock like any other window. Either way, Ada asked first, and the tests expect her to get the best seat and Bo the next one, or "sold out" if there was only one. The tests can only send Bo in at `between`, but no window should be able to get in anywhere between Ada's look at the plan and her ticket.

Run them, and the three fail every time: Ada and Bo are both sold A1. The comment in the starter says what its author meant to do. Every look at the plan and every change to it is made under the lock, and the seat still goes twice. Fix `sell_best_available` so that no window can ever be sold a seat another window has.

Two messages you may meet on the way:

- **E0596** "cannot borrow `seats` as mutable, as it is not declared as mutable", if you keep a guard in a variable and then call `issue` through it: `issue` takes `&mut self`, so the guard has to be `mut`, as `waiting` was in core's example.
- "still waiting after 2 seconds for Ada's sale: is something deadlocked?", if your code calls `lock()` while the same thread still holds a guard from the same mutex. A `RefCell` would panic there; a `Mutex` won't hand over the lock, and today it waits for the guard to be dropped, and the thread that would drop it is the one waiting.

If the test's own checks fail, you'll see "sell_best_available should call between once the seat is found" or "between should be called before the ticket is issued".

<!-- stage: stretch2 -->
One night the ticket printer at window 3 jams, and the code driving it panics while the window holds the plan's lock. From then on, every sale at every window panics too, and the box office is shut for the rest of the night. This stage has no new module: the code to fix is in the files you have.

The tests make it happen on purpose. Each one starts a thread that takes the plan's lock and panics while it holds the guard, with "the ticket printer at window 3 jammed", before changing anything. Then it sells at other windows, with `sell`, `serve` and `sell_best_available`. Every test fails, every time, and each one's output shows the panics in this order. First the jam, from `tests/stretch2.rs`. Then "called `Result::unwrap()` on an `Err` value: PoisonError { .. }", from an `unwrap` after a `lock()` in your code: once, or, in the test that opens several windows with `serve`, once for each window's thread, in no fixed order, with `serve`'s own "a window's thread panicked: Any { .. }" among them. Last, the test's own "the thread running the sales after the jam panicked before answering". The test runner keeps a test's output to itself unless the test fails, so once these tests pass you won't see the jam's message.

Here is what happened. When a thread panics while it holds a `MutexGuard`, dropping the guard on the way out marks the mutex as *poisoned*: the thread was in the middle of something, and the value may be half-changed. From then on, every `lock()` returns `Err(PoisonError)` instead of `Ok(guard)`, and `unwrap()` turns that into a panic on the thread that asked. That's the `Result` that core told you to `unwrap()`. The lock itself is free again; the `Err` is a warning, and it carries the guard: `into_inner()` on the error hands the guard over. `is_poisoned()` says whether a mutex is poisoned.

```rust
use std::sync::Mutex;

let scores = Mutex::new(vec![3, 1]);
let total: i32 = match scores.lock() {
    Ok(scores) => scores.iter().sum(),
    Err(poisoned) => {
        let scores = poisoned.into_inner();   // the guard, as `lock` would have given it
        scores.iter().sum()
    }
};
```

A `Result`'s `unwrap_or_else` takes a function that turns the error into a value. A closure will do, and so will the name of a function with the right signature: `std::sync::PoisonError::into_inner` takes a `PoisonError<G>` and returns the `G` inside it. If you name it without importing it, it's **E0433** "cannot find type `PoisonError` in this scope".

Which to do is a decision about the data, not about the lock:

- If a thread that panicked while it held the guard could have left the value half-changed, so that carrying on would give wrong answers, then a panic elsewhere means this thread can't trust the data either. Pass the panic on: `unwrap()` or `expect("...")`.
- If no panic can leave the value half-changed, the data is as good as it was, and the right thing is to take the guard from the error and carry on.

Look at what a thread holding the plan's guard can do to it, and decide which case the box office is in. Then make every window that locks the plan keep selling.

If you `match` on the `Result` and call `lock()` again inside the `Err` arm, you'll wait for ever, and the tests will say "still waiting after 2 seconds": while the error is still around, so is the guard inside it.

<!-- stage: stretch3 -->
The busiest thing the windows do is look: is D4 free, how many seats are left. Sales are rarer. Add the last module to `src/lib.rs`:

```rust
pub mod stretch3;
```

It compiles. It has a box office of its own, with the plan inside it:

```rust
pub struct BoxOffice                                                  // fields private: the seating plan, behind a lock
impl BoxOffice {
    pub fn new(plan: SeatingPlan) -> BoxOffice
    pub fn with_plan<R>(&self, look: impl FnOnce(&SeatingPlan) -> R) -> R   // runs look on the plan
    pub fn is_free(&self, seat: &str) -> bool
    pub fn seats_left(&self) -> usize
    pub fn sell(&self, ticket: Ticket) -> Result<(), SaleError>            // as core's sell
}
```

```rust
let office = BoxOffice::new(SeatingPlan::new(&["D1", "D2"]));
office.sell(Ticket::new("D1", "Ada"))                   // Ok(())
office.with_plan(|plan| plan.tickets().len())           // 1
office.seats_left()                                     // 1
```

Every method takes `&self`, so the tests share one `BoxOffice` between threads in an `Arc`. Core's functions keep their `Mutex`; this stage's type is separate, so changing it doesn't touch them.

The starter keeps the plan in a `Mutex`, and that's correct: nobody ever sees a sale half-made. But only one window at a time can hold a `Mutex`, so a window that only wants to look waits for every other window that only wants to look. The rule a `RefCell` checks, many readers or one writer, would let them all look at once. `std::sync::RwLock<T>` is that rule across threads, and like a `Mutex` it waits where a `RefCell` would panic:

- `read()` gives an `RwLockReadGuard<T>`, which derefs to `&T`. Any number of threads can hold one at the same time.
- `write()` gives an `RwLockWriteGuard<T>`, which derefs to `&mut T` as well. While one is held there's no other guard of either kind: `write()` waits for every reader to finish, and `read()` waits for the writer.
- Both return a `Result`, poisoned, as a `Mutex` is, if a thread panics while it holds a write guard.

```rust
use std::sync::RwLock;

let timetable = RwLock::new(vec!["08:15", "08:45"]);
let first = timetable.read().unwrap()[0];        // a read guard, for this statement
timetable.write().unwrap().push("09:15");        // a write guard, for this statement
```

Two tests fail, after a second and a half each, every time. In both, two windows call `with_plan` on separate threads, and each `look`, while it's still looking, tells the other it's in and waits up to a second and a half to hear the same back. With the starter one of them waits that out and fails with "the first window looked at the plan for a second and a half and the other window never got in" (or "the second window"). The other test also checks that the two windows were looking at the one plan in the box office, not a copy each: each `look` turns its `&SeatingPlan` into the plan's address in memory, as a number, with `plan as *const SeatingPlan as usize`, and the test compares them. A copy is somewhere else: "each window looked at a copy of the plan".

Change the field to an `RwLock<SeatingPlan>`, and give each method the kind of guard that matches what it does. On the way:

- **E0599** "no method named `lock` found for struct `std::sync::RwLock<T>` in the current scope": an `RwLock` has no `lock`.
- **E0433** "cannot find type `Mutex` in this scope" in `new`, once the import goes; or, if the import stays, **E0308** "mismatched types", "expected `RwLock<SeatingPlan>`, found `Mutex<SeatingPlan>`".
- **E0596** "cannot borrow data in dereference of `std::sync::RwLockReadGuard<'_, SeatingPlan>` as mutable", with the help "trait `DerefMut` is required to modify through a dereference, but it is not implemented for `std::sync::RwLockReadGuard<'_, SeatingPlan>`", if a method that changes the plan takes a read guard.

Whether the readers really run at the same moment depends on the machine; what the tests check is only that one reader doesn't have to wait for another.
