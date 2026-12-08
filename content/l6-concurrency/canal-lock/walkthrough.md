<!-- stage: core -->
Each function took the gate nearest its boat first. That sounds sensible, and it's the whole bug: `go_up` took the lower gate and then the upper, and `go_down` took the upper and then the lower. Stop both boats in `between`, as the tests did, and the boat going up holds the lower gate and wants the upper, while the boat going down holds the upper and wants the lower. Each is waiting for a guard the other will only drop once it has what it's waiting for. That's a cycle, and a cycle of waiting is a deadlock.

The cure is to make a cycle impossible: agree one order for taking the mutexes, and take them in that order everywhere.

```rust
pub fn go_up(gates: &Gates, boat: &str, between: impl Fn()) {
    let mut upper = gates.upper.lock().unwrap();
    between();
    let mut lower = gates.lower.lock().unwrap();
    lower.pass(boat);
    upper.pass(boat);
}

pub fn go_down(gates: &Gates, boat: &str, between: impl Fn()) {
    let mut upper = gates.upper.lock().unwrap();
    between();
    let mut lower = gates.lower.lock().unwrap();
    upper.pass(boat);
    lower.pass(boat);
}
```

Now whichever boat takes the upper gate first goes through, and the other waits at the upper gate holding nothing, so there's nothing for anyone to wait on in return. Lower-then-upper everywhere works just as well; what matters is that there's one order. In a bigger program, the order is a rule you write down next to the mutexes, because the compiler can't check it.

The tests could only stop the boats at `between`, but the rule is about every moment: any two passages that take the gates in opposite orders can deadlock, wherever the scheduler happens to pause them.

Two fixes look right and aren't. Taking the first gate, recording the boat, dropping that guard and only then taking the second never deadlocks, because nobody holds two guards at once. But a boat in the chamber no longer has both gates: the other boat gets in behind it, and the gates see the boats in different orders, which is what the order test caught. Wrapping both gates in a third mutex also prevents the deadlock, but then the gates' own mutexes do nothing, and it's no help to code that takes the gates without it; the tests assume the gates' mutexes are the only ones.

<!-- stage: stretch1 -->
The starter held the chamber's guard from `enter` to `leave`, sluice and all. The sluice's thread needed the chamber's mutex to call `fill`, so it waited for that guard to be dropped, and `raise` waited for the sluice's thread to finish before it would drop it. One mutex this time, but still a cycle: a thread holding a guard and waiting for a thread that wants it.

With the sluice on the same thread, it's simpler still. The thread asks for a mutex it holds, and the standard library leaves that unspecified except that the call won't succeed: it may panic or wait for ever, and today it waits.

The fix is to let go before calling out:

```rust
pub fn raise(chamber: &Mutex<Chamber>, boat: &str, sluice: impl FnOnce()) -> Result<(), Occupied> {
    chamber.lock().unwrap().enter(boat)?;
    sluice();
    chamber.lock().unwrap().leave();
    Ok(())
}
```

Each guard is a temporary, dropped at the end of its statement, so nothing is held while the sluice runs. `let mut inside = ...;` with `drop(inside);` before the sluice and a new guard after it is the same fix written out.

The starter's comment had the reason for holding on: no other boat should get in while the chamber fills. The guard isn't what keeps them out. `enter` records the boat in the chamber, under the guard, in one step, and from then on every other `enter` sees it and returns `Err(Occupied(...))`. That's Box office's held seat: mark it under the mutex, let go for the slow part, come back to finish. Box office's rule, a check and the act it decides under one guard, is still kept, inside `enter`.

So: hold a guard across the steps that must happen together, and let go before you call anything that might take a mutex or wait, such as a closure someone handed you, a `join`, or a `recv`. Calling out while holding a guard means your correctness depends on code you can't see.

Two wrong fixes: calling `leave` before the sluice, or the sluice before `enter`, never deadlocks, but the sluice fills an empty chamber, and the tests say "should be in the chamber while it fills".

<!-- stage: stretch2 -->
The starter had two bugs, one on each side of the condvar.

`set` changed the level and told nobody. A boat asleep in `wait` stays asleep until the condvar is notified; it doesn't watch the state. So `set` has to notify after the change.

`wait_for` waited first and looked afterwards. A boat whose level had already come slept, waiting for news that was never coming: the change it wanted happened before it started listening. That's a *lost wake-up*, and the cure is to look at the state, under the guard, before waiting, every time:

```rust
pub fn set(&self, level: Level) {
    let mut water = self.water.lock().unwrap();
    water.level = level;
    self.changed.notify_all();
}

pub fn wait_for(&self, level: Level) {
    let mut water = self.water.lock().unwrap();
    water.waiting += 1;
    while water.level != level {
        water = self.changed.wait(water).unwrap();
    }
    water.waiting -= 1;
}
```

The look and the wait happen under one guard, and `wait` lets go and sleeps in one step, so there's no gap for `set` to slip through between "it isn't high yet" and "asleep". That's Box office's check-and-act rule again, with waiting as the act. `notify_all` could equally come after the guard is dropped: what matters is that the level changed under the mutex.

The `while` matters even though no test can show it. `wait` can return when nobody notified, and with `notify_all` a boat waiting for high water also wakes when the chamber empties. An `if` in place of the `while` passes these tests and is still wrong: it would send a boat through at the wrong level the first time it woke for any other reason. `wait_while` writes the loop for you:

```rust
let water = self.changed.wait_while(water, |water| water.level != level).unwrap();
```

`notify_one` would wake one of the three boats waiting for high water, and nothing would wake the other two. It's right only when any one waiter can use the news and the others couldn't; here every waiter for that level can go. Asking `level()` in a loop, without the condvar, passes the tests too, but it keeps a CPU busy asking, which is what the condvar is for.

<!-- stage: stretch3 -->
The starter made the barrier inside each boat's thread, so every boat had a barrier of its own, made for the whole convoy. Each boat waited for others that could never arrive at its barrier, because they were waiting at theirs. A `Barrier` counts only the threads that call `wait` on it, as a `Mutex` only protects what's inside it.

One barrier for the convoy, borrowed by every boat's thread:

```rust
pub fn convoy(boats: &[&str], log: &Mutex<Vec<Event>>) {
    let all_ready = Barrier::new(boats.len());
    thread::scope(|s| {
        for &boat in boats {
            let all_ready = &all_ready;
            s.spawn(move || {
                log.lock().unwrap().push(Event::Ready(boat.to_string()));
                if all_ready.wait().is_leader() {
                    log.lock().unwrap().push(Event::Horn(boat.to_string()));
                }
                log.lock().unwrap().push(Event::SetOff(boat.to_string()));
            });
        }
    });
}
```

`let all_ready = &all_ready;` makes a reference for the `move` closure to take, so each thread moves in a copy of the reference and the barrier stays in `convoy`. The scope guarantees every thread has finished before `convoy` returns, so the borrow is safe. An `Arc<Barrier>` with an `Arc::clone` for each boat works too, and is what you'd need with `thread::spawn`.

Every boat logs `Ready` before it waits, and no boat's `wait` returns until all of them have called it, so every `Ready` is in the log before any `SetOff`, on every run, however the threads are scheduled. `is_leader` picks one boat to sound the horn, without the boats having to agree among themselves which.

A barrier isn't a `join`. `join` waits for a thread to finish; a barrier waits for threads to reach a point and then lets them all carry on, and it can be used again by the next group.

Wrong fixes: `Barrier::new(1)` in each thread never blocks, but every boat is the leader of its own barrier, and three horns sound. A barrier one too small lets all but one boat go and leaves the last waiting for ever. Dropping the barrier and letting the first boat in the list sound the horn failed the tests on every run here, but only because of how the threads happened to be scheduled: nothing in that code stops a boat setting off before the others are ready.
