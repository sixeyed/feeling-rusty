<!-- stage: core -->
The starter measured the wait instead of limiting it. It could only look at the clock once `next_taxi` had finished, so with no taxi coming it never looked at all, and when a taxi came late it had already taken it off the rank before deciding the customer had gone. The limit has to wrap the waiting:

```rust
pub async fn wait_for_taxi(rank: &Rank, patience: Duration) -> Option<Taxi> {
    timeout(patience, rank.next_taxi()).await.ok()
}
```

`timeout` gives back a new future, a `Timeout`, that owns the one you handed it. Each time it's polled it polls the inner future first, and only if that isn't ready does it look at its timer. So a taxi already on the rank is taken however short the patience: tokio's documentation promises that a future which completes at once gives `Ok`, whatever the duration. When the timer fires first, the answer is `Err(Elapsed)`, and `Result::ok` turns the two into the `Some` and `None` the function returns.

What happens to the `next_taxi` future when time runs out? It's dropped along with the `Timeout`, at the end of the statement. That is all cancelling a future is in Rust: there's no `cancel` method, you stop polling it and drop it, and the code after the `.await` it was stopped at never runs. Whether that's safe depends on the future. `next_taxi` only takes a taxi from the queue in the poll that returns it, so dropping it part way takes nothing, and the late taxi stays for the next customer. That idea comes back in stretch 2.

On the tests' paused clock none of this waits. When every task is waiting on a timer, tokio moves the clock straight to the next one, which is why a thirty-second patience runs out in no real time, and why a wait for ever reaches the tests' hour at once.

`timeout_at` takes an `Instant` instead of a `Duration`, which suits a deadline shared by several waits, such as a customer who'll wait until 10:15 whatever happens.

<!-- stage: stretch1 -->
Three things can end a booking, so the function waits on all three and takes the first:

```rust
pub async fn book(rank: &Rank, patience: Duration, cancel: oneshot::Receiver<()>) -> Outcome {
    tokio::select! {
        taxi = rank.next_taxi() => Outcome::Picked(taxi),
        _ = cancel => Outcome::Cancelled,
        () = sleep(patience) => Outcome::GaveUp,
    }
}
```

`select!` polls every branch's future on the current task. When one finishes and its output matches the pattern, the macro drops all the others and runs that branch's expression. So a cancel at ten seconds ends the booking at ten seconds, and the `next_taxi` and `sleep` futures are dropped where they stand. That's the lesson of this stage: in async Rust the branch that loses is cancelled simply by being dropped, and because `next_taxi` is cancel safe, a dropped one leaves the taxi on the rank.

The pattern on the cancel branch matters. Awaiting a `oneshot::Receiver` gives `Ok(())` for a cancel and `Err(RecvError)` for a hang-up, and `_` matches both. Write `Ok(()) = cancel` instead, and a hang-up doesn't match: `select!` disables that branch for the rest of the call and goes on waiting for the others, which is the right tool when a dropped sender should mean "never", and wrong here.

By default `select!` checks the branches in a random order each time, so that one that's always ready can't starve the rest. If a taxi is waiting and the customer has already cancelled, either can win. `biased;` as the first line makes it check them top to bottom instead. Nothing here needs it.

Two smaller points. The receiver is moved into the `select!`, which is fine because it runs once; in a loop you'd write `&mut cancel`, which works because a `oneshot::Receiver` is `Unpin`. And `sleep(patience)` as a third branch does the job `timeout` did in the core; `timeout(patience, async { tokio::select! { .. } })` is just as good.

<!-- stage: stretch2 -->
Bea's name was inside the `take_call` future. At ten seconds `take_call` read it and went back to waiting for her pickup. At twenty the taxi came in, the taxi branch won, and `select!` dropped `take_call` with the name in one of its local variables. Round the loop, a brand new `take_call` started from nothing, and at thirty seconds took "Station Road" for a name.

The fix is to keep anything a lost race mustn't lose outside the futures `select!` drops:

```rust
pub async fn dispatch(mut line: mpsc::Receiver<String>, rank: &Rank) -> Shift {
    let mut waiting = VecDeque::new();
    let mut jobs = Vec::new();
    let mut name = None;

    loop {
        tokio::select! {
            message = line.recv() => match (message, name.take()) {
                (None, _) => break,
                (Some(first), None) => name = Some(first),
                (Some(pickup), Some(name)) => waiting.push_back(Booking { name, pickup }),
            },
            taxi = rank.next_taxi(), if !waiting.is_empty() => {
                let booking = waiting.pop_front().expect("a booking is waiting");
                jobs.push(Job { taxi, booking });
            }
        }
    }

    Shift { jobs, waiting: waiting.into() }
}
```

Now each branch's future does one `.await` and holds nothing. `recv` is cancel safe, as tokio's documentation for `select!` says: a message is either returned or left in the channel. The half-finished call lives in `name`, which belongs to the loop.

tokio's documentation gives the test: a future is cancel safe if dropping it before it finishes and starting a new one loses nothing. Look at each `.await` in it and ask whether stopping there for good would be all right. `take_call` fails at its second. So do `read_exact` and `write_all` on a socket, which tokio lists as not cancel safe for the same reason. `Mutex::lock` and `Semaphore::acquire` lose only their place in the queue.

Two other fixes work. Pin one `take_call` future outside the loop with `tokio::pin!` and select on `&mut` it, making a new one only after it finishes, though it needs the line moved in and handed back rather than borrowed. Or read calls on a task of their own that sends whole bookings down a second channel. Adding `biased;` doesn't help: the phone branch isn't ready at twenty seconds, whichever order it's checked in.

<!-- stage: stretch3 -->
Both fixes are in `book`:

```rust
pub fn book(&mut self, name: &str, patience: Duration) -> CancellationToken {
    let token = self.shutdown.child_token();
    let rank = self.rank.clone();
    let booking = token.clone();
    let task = tokio::spawn(async move {
        tokio::select! {
            taxi = rank.next_taxi() => Outcome::Picked(taxi),
            () = booking.cancelled() => Outcome::Cancelled,
            () = sleep(patience) => Outcome::GaveUp,
        }
    });
    self.bookings.push((name.to_string(), task));
    token
}
```

`is_cancelled` only answers at the moment you ask, so the starter's tasks learned about a shutdown when their wait was over. `cancelled()` is a future that finishes when the token is cancelled, at once if it already is, and its documentation says it's cancel safe, so it sits in `select!` beside the taxi and the patience, like the oneshot did in stretch 1.

A clone of a token is the same token, so the starter's customers each held the office's own shutdown switch. `child_token` makes a token that's cancelled whenever its parent is, but whose own `cancel` doesn't touch the parent; a child of a token that's already cancelled starts cancelled. So one cancel stops one booking, a shutdown reaches every booking and every customer, and children can have children, for a tree of work that stops from any branch down.

Compare `JoinSet::abort_all` from Launderette (a single `JoinHandle` has `abort`, which does the same for one task). Aborting stops a task from outside, at whatever `.await` it's waiting on, and its handle gives a `JoinError` instead of an answer. A token asks the task to stop, and the task decides how: here it returns `Cancelled` and leaves the rank as it was, so `finish` has a ticket for everyone. That's why tokio's guide to graceful shutdown uses a `CancellationToken`: work stops at a point the code chose.

`tokio-util` has shorthands for the same thing. `token.run_until_cancelled(future).await` gives `Some(output)`, or `None` if the token was cancelled first, and `drop_guard()` gives a guard that cancels the token when it's dropped, for work that must stop when its owner goes away.
