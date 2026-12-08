The canal lock at Hebble End lifts boats from one stretch of canal to the next: a chamber of water with a gate at each end, filled and emptied by sluices. Every boat going through runs on a thread of its own, and the library that lets them through keeps stopping dead. The tests are right; the code is wrong.

One word needs care here. In this challenge "the canal lock" is always the one with water in it. The Rust kind is always "a mutex", taking one is calling `lock()`, and what that gives you is "a guard".

<!-- stage: core -->
Box office ended with a warning: taking two different mutexes at once is where real care is needed. This is why.

`src/lib.rs` has the chamber's gates, each behind a mutex of its own, so that only one boat at a time can use a gate:

```rust
pub struct Gate                                   // fields private: the boats that have gone through it
impl Gate {
    pub fn pass(&mut self, boat: &str)            // records boat going through
    pub fn passed(&self) -> &[String]             // every boat through this gate, in order
}

pub struct Gates { pub upper: Mutex<Gate>, pub lower: Mutex<Gate> }
impl Gates {
    pub fn new() -> Gates                         // two gates nobody has gone through
}
```

and two functions that take a boat through the chamber:

```rust
pub fn go_up(gates: &Gates, boat: &str, between: impl Fn())     // in at the lower gate, out at the upper
pub fn go_down(gates: &Gates, boat: &str, between: impl Fn())   // in at the upper gate, out at the lower
```

- A boat in the chamber has both gates to itself: each function holds both gates' mutexes for the whole passage, and records the boat at both gates while it holds them. So the boats go through the upper gate in the same order as the lower one.
- `between` is a hook the tests use. Each function calls it once, after it has taken one gate's mutex and before it takes the other's. Keep calling it there. Outside the tests it does nothing: `go_up(&gates, "Ada", || {})`.

```rust
let gates = Gates::new();
go_up(&gates, "Ada", || {});
go_down(&gates, "Bo", || {});
gates.upper.lock().unwrap().passed()   // ["Ada", "Bo"]
gates.lower.lock().unwrap().passed()   // ["Ada", "Bo"]
```

One boat at a time, everything works. Two of the five tests send a boat up and a boat down at the same moment, and they fail every time, after two seconds, with "still waiting after 2 seconds for both boats to pass: has each boat taken one gate's mutex and stopped, waiting for the other's?"

That's a *deadlock*: two threads each hold a mutex the other is waiting for, so neither can go on, and neither will ever let go. Nothing panics and nothing returns an error: `lock()` just never comes back, and the program stops where it is, using no CPU at all. Rust's type system doesn't prevent it. Ownership and `Send` and `Sync` rule out data races at compile time, but whether a thread will ever get the mutex it asks for depends on what the other threads are doing when it asks, and the compiler can't see that. So a deadlock is safe Rust: it's a bug in the logic, and avoiding it is your job.

How the tests make it happen every time, rather than now and then:

- Every test runs the code on a thread of its own and waits up to two seconds for it. If time runs out, the test fails with "still waiting after 2 seconds for ...", with what it was waiting for and a question. If the code panics, it fails at once with "the thread waiting for ... panicked before answering", and the panic's own message is above it in the output. A thread that's stuck stays stuck, but it can't hold up the other tests: each test builds gates of its own, and the test program ends when the last test has reported.
- First the test sends one boat up and one boat down, each on its own, to find out which gate's mutex each holds when it calls `between`. Inside `between` it tries both gates' mutexes with `try_lock`, which you met in Box office's tests and which never waits: the one it can't take is the one the boat holds. If `between` isn't called once, holding exactly one gate's mutex, the test says so: "go_up should call between once, after taking one gate's mutex and before taking the other's", "go_up should call between while it holds one gate's mutex, not before", or "go_up should call between before it takes the second gate's mutex" (or the same for `go_down`).
- Then it sends a boat up and a boat down at the same moment, on two threads. If they hold different gates' mutexes at `between`, each boat's `between` waits at a `std::sync::Barrier` made for two threads, which holds back whichever boat gets there first until the other arrives. So both have taken their first gate before either tries for its second. If they hold the same gate's mutex at `between`, the second boat can't get to `between` until the first has gone through, so there's nothing to wait for, and `between` does nothing.
- One of those two tests then checks the order: "the boats went through the two gates in different orders, so both were in the chamber at once".

Fix `go_up` and `go_down` so that two boats can never stop each other dead, whatever moment they arrive. Keep `Gates` as it is, two mutexes and nothing else.

<!-- stage: stretch1 -->
Next the chamber itself. The code is in `src/stretch1.rs`, which isn't part of the library yet. Add this line to `src/lib.rs`:

```rust
pub mod stretch1;
```

It compiles. It uses `Level` from `src/lib.rs`, `Low` or `High`, and has the chamber and one function:

```rust
pub struct Occupied(pub String);                  // the boat that's already in the chamber

pub struct Chamber                                // fields private: the level, the boat in it, the boats raised
impl Chamber {
    pub fn new() -> Chamber                       // empty, at Level::Low
    pub fn level(&self) -> Level
    pub fn boat(&self) -> Option<&str>            // the boat in the chamber, if any
    pub fn raised(&self) -> &[String]             // every boat raised, in order
    pub fn enter(&mut self, boat: &str) -> Result<(), Occupied>   // lets boat in, if no other boat is in
    pub fn fill(&mut self)                        // the water goes up to Level::High
    pub fn leave(&mut self)                       // the boat goes out at the top, is recorded as raised, and the chamber empties to Low
}

pub fn raise(chamber: &Mutex<Chamber>, boat: &str, sluice: impl FnOnce()) -> Result<(), Occupied>
```

- `raise` lets the boat into the chamber, calls `sluice` once to fill it, and lets the boat out at the top. If another boat is in the chamber, it returns that `Err(Occupied(...))` and doesn't call `sluice`.
- The sluice is a machine of its own: to fill the chamber, it takes the chamber's mutex and calls `fill`. In the tests it does that on a thread of its own and waits for that thread to finish, or, in one test, on the thread that called `raise`.

```rust
let chamber = Mutex::new(Chamber::new());
raise(&chamber, "Ada", || chamber.lock().unwrap().fill())   // Ok(())
chamber.lock().unwrap().raised()                            // ["Ada"]
```

Four of the five tests fail every time, after two seconds: "still waiting after 2 seconds for Ada to be raised: is the sluice's thread waiting for a mutex the raise is holding?", and the same for three boats, or for Ada with Bo arriving while the chamber fills (in that test Bo asks to come in, on a thread of his own, while the sluice is running, and the sluice waits to hear his answer before it fills). There's only one mutex this time, so it isn't the order things are taken in.

The fourth test's sluice takes the chamber's mutex on the thread that called `raise`. The standard library says that a thread calling `lock()` on a mutex it already holds won't get it: the call "might panic or deadlock". On macOS and Linux today it waits for ever, and you'll see "still waiting after 2 seconds for Bo to be raised: is the sluice taking a mutex this same thread already holds?" On a platform where it panics, you'd see "the thread waiting for Bo to be raised panicked before answering" instead. Either way the test fails until the code is right.

Fix `raise`. Whatever you change, no boat may ever get into the chamber while another is in it, and the boat must be in the chamber while the sluice fills it. The tests will tell you if it isn't: "Ada should be in the chamber while it fills", "Bo should be told Ada is in the chamber", "raise should call the sluice to fill the chamber".

On the way you may meet **E0382** "borrow of moved value: `inside`", with "value moved here" at a `drop(inside)` and "value borrowed here after move" below it. Once a guard has been dropped, it's gone, and so is your way to the chamber through it.

<!-- stage: stretch2 -->
Boats wait at the canal lock for the chamber to be at their level: low for a boat coming up from below, high for one coming down from above. Add the next module to `src/lib.rs`:

```rust
pub mod stretch2;
```

It compiles. It has the chamber's water level, which boats can wait on:

```rust
pub struct WaterLevel                             // fields private: a Mutex and a Condvar
impl WaterLevel {
    pub fn new(level: Level) -> WaterLevel        // no boats waiting
    pub fn level(&self) -> Level
    pub fn waiting(&self) -> usize                // how many boats are in wait_for now
    pub fn set(&self, level: Level)               // the keeper fills or empties the chamber
    pub fn wait_for(&self, level: Level)          // a boat waits until the water is at level
}
```

A boat waiting for the water could ask "is it my level yet?" over and over, but that spends a whole CPU asking. A *condition variable* lets a thread sleep until another thread tells it something has changed. `std::sync::Condvar` always works with a `Mutex`, which guards the state the waiting is about:

- `Condvar::new()` makes one. Keep it next to its mutex, for example as two fields of one struct.
- `wait(guard)` takes your guard, lets go of the mutex and puts the thread to sleep, in one step, so nothing can change between letting go and sleeping. When the thread wakes, `wait` takes the mutex again before it returns, and gives you a guard: it returns a `LockResult<MutexGuard<T>>`, poisoned in the same way as `lock()`.
- `notify_one()` wakes one thread waiting on the condvar, if any is. `notify_all()` wakes every one of them. Neither needs a guard, but the state they're telling about must be changed under the mutex, or a waiter can look, miss the change and sleep through it.
- A thread can wake when nobody notified it, which is called a *spurious wake-up*, and by the time a woken thread has the mutex again, another thread may have changed the state back. So after `wait` returns, look at the state again before you trust it. The usual way to write that is a `while` loop around `wait`; `wait_while(guard, condition)` is the same loop, written for you.

Here's a bakery, where customers wait for bread:

```rust
use std::sync::{Condvar, Mutex};

let shelf = Mutex::new(0u32);              // loaves on the shelf
let restocked = Condvar::new();

// a customer
let mut loaves = shelf.lock().unwrap();
while *loaves == 0 {
    loaves = restocked.wait(loaves).unwrap();   // asleep, and the shelf's mutex is free
}
*loaves -= 1;

// the baker, on another thread
*shelf.lock().unwrap() += 6;
restocked.notify_all();
```

Every test in this stage fails every time, after two seconds. One with "still waiting after 2 seconds for a boat to go through a chamber already at its level: is the boat waiting for a change that happened before it arrived?" The other three with "still waiting after 2 seconds for the waiting boats to go once the level changed: did anything wake them when the water reached their level?" Those three start one or three boats, each on a thread of its own, all calling `wait_for` for the same level. Then the test asks `waiting()` over and over, with `thread::yield_now()` between asks to let the other threads run, until every boat is counted as waiting, and only then calls `set`.

Fix `set` and `wait_for`. As well as the tests, this stage checks that `src/stretch2.rs` uses `notify_all`: comments aside, the word `notify_all` must appear in it. That's there because the test with three boats can't always tell `notify_one` from `notify_all`: on some platforms a boat that's on its way to sleep when the notification comes wakes up as well.

If you write `wait` without keeping what it returns, as in `self.changed.wait(water).unwrap();`, it's **E0382** "borrow of moved value: `water`", with "value moved here, in previous iteration of loop". The help that comes with it suggests moving the `wait` out of the loop. Don't: `wait` takes the guard and hands back a new one, and the loop needs that new one.

No test can make a spurious wake-up happen, so none of them checks that your code survives one. Write it as though one could come at any moment, because the standard library says it can.

<!-- stage: stretch3 -->
Some days boats go through in a convoy, and a convoy sets off together: no boat leaves its mooring until every boat in it is ready, and one of them sounds its horn to tell the keeper they're coming. Add the last module to `src/lib.rs`:

```rust
pub mod stretch3;
```

It compiles. It has:

```rust
pub enum Event { Ready(String), Horn(String), SetOff(String) }   // each with the boat's name

pub fn convoy(boats: &[&str], log: &Mutex<Vec<Event>>)
```

- `convoy` starts one thread for each boat and returns when they've all set off. Each boat logs `Ready`, then waits until every boat in the convoy is ready. Then exactly one of them logs `Horn`, and every boat logs `SetOff`.
- So in the log, every `Ready` comes before every `SetOff` and before the `Horn`. The `Horn` and the `SetOff`s can come in any order.

`std::sync::Barrier` is what Pizza ovens' and Harbour's tests used to hold threads back until they had all arrived, and here you use one yourself:

- `Barrier::new(n)` makes a barrier for `n` threads.
- `wait()` blocks until `n` threads have called it, then lets all `n` go at once. The barrier can be used again: the next `n` calls to `wait` make the next group.
- `wait()` returns a `BarrierWaitResult`. Its `is_leader()` is `true` for exactly one thread of each group, whichever the barrier picks, and `false` for the rest.
- `Barrier::new(0)` and `Barrier::new(1)` never block anyone.

Here are three runners who start a race together, one of them firing the gun:

```rust
use std::sync::{Arc, Barrier};
use std::thread;

let on_your_marks = Arc::new(Barrier::new(3));
let runners: Vec<_> = (1..=3)
    .map(|lane| {
        let on_your_marks = Arc::clone(&on_your_marks);
        thread::spawn(move || {
            if on_your_marks.wait().is_leader() {
                println!("bang");               // once
            }
            println!("lane {lane} is off");     // never before all three are at the line
        })
    })
    .collect();
```

Three of the five tests fail every time, after two seconds, with "still waiting after 2 seconds for the convoy to set off: is a boat waiting for boats that will never come?" A convoy of one boat, and an empty one, work already. Fix `convoy`. When the convoy does set off, the tests will tell you if the log is wrong: "a boat set off before every boat was ready", "one horn should sound, not 3", "the horn sounded before every boat was ready".

On the way you may meet **E0382** "use of moved value: `all_ready`", with "value moved into closure here, in previous iteration of loop": a `move` closure takes what it uses, and the first boat's thread would take it all.
