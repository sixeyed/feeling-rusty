<!-- stage: core -->
```rust
impl Programme {
    pub fn duration(self) -> Duration {
        let minutes = match self {
            Programme::Quick => 20,
            Programme::Wool => 30,
            Programme::Cotton => 40,
            Programme::Towels => 60,
        };
        Duration::from_secs(minutes * 60)
    }
}

pub async fn wash(load: &Load) -> Result<Washed, WashError> {
    assert!(load.kilos > 0, "ticket {} is an empty load", load.ticket);
    let started = Instant::now();
    if load.kilos > CAPACITY_KG {
        sleep(load.programme.duration() / 2).await;
        return Err(WashError::OffBalance { ticket: load.ticket });
    }
    sleep(load.programme.duration()).await;
    Ok(Washed {
        ticket: load.ticket,
        started,
        finished: Instant::now(),
    })
}

pub async fn wash_in_turn(loads: &[Load]) -> Vec<Result<Washed, WashError>> {
    let mut results = Vec::with_capacity(loads.len());
    for load in loads {
        results.push(wash(load).await);
    }
    results
}
```

Apart from `async` and `.await`, that's code you could have written in Level 3, and that's the point: async Rust reads top to bottom like the blocking kind. What changes is what a call means. The compiler turns the body of an `async fn` into a type that implements `Future`, a state machine with a state for each `.await`, and calling `wash` only builds one, holding `load`. Nothing in the body runs until something polls the future, which is what `.await` does, and that's why the test that waits fifteen minutes before awaiting sees the wash start at fifteen minutes. Even the `assert!` waits: an empty load panics when its wash is first awaited, not when `wash` is called.

`wash` takes `&Load`, so its future borrows the load, and the future's type carries that borrow's lifetime, as any struct holding a reference would. That's harmless while you await the future in the same function. Stretch 2 is where it starts to matter.

`wash_in_turn` takes the sum of the times because each `.await` finishes one wash before the loop moves on. On the paused clock the sum is exact: tokio moves the clock to each timer in turn, and the second wash's `started` is the first's `finished` to the nanosecond.

A program needs a runtime to poll its first future. `#[tokio::main]` on an `async fn main` writes an ordinary `main` that builds one and blocks on the body. Its default flavour is a thread for each core, which needs tokio's `rt-multi-thread` feature: with only `rt`, as here, the build stops with "The default runtime flavor is `multi_thread`, but the `rt-multi-thread` feature is disabled.", and `#[tokio::main(flavor = "current_thread")]` is the one-thread runtime that `#[tokio::test]` uses by default.

The mistakes that matter are the silent ones. A missing `.await` on `sleep` builds a timer and throws it away; the compiler warns, and the wash takes no time at all. `std::thread::sleep` compiles without a word and blocks the thread the runtime runs on: on the paused clock it really waits, and no other future on that thread can move while it does.

<!-- stage: stretch1 -->
```rust
pub async fn wash_side_by_side(
    first: &Load,
    second: &Load,
) -> (Result<Washed, WashError>, Result<Washed, WashError>) {
    tokio::join!(wash(first), wash(second))
}

pub async fn wash_both(first: &Load, second: &Load) -> Result<(Washed, Washed), WashError> {
    tokio::try_join!(wash(first), wash(second))
}
```

Both lines call `wash` twice before anything is awaited, so two futures exist at once, and the macro polls both. When one is waiting on its timer, the other gets a turn; when both are waiting, the whole function is waiting, and the runtime has the thread back. That's concurrency on one task: two washes in progress, but never two pieces of code running at the same instant. Tokio's docs put it as "concurrently but not in parallel", and the cost is that a branch that blocks the thread stops the other branch too. Each time the joined future is woken, tokio's macros take turns over which branch they poll first, so neither can starve the other.

`try_join!` is `join!` with an early exit. When `wash(second)` gives `Err` at ten minutes, `try_join!` returns it and the future for `wash(first)` is dropped, halfway through its sleep. Dropping a future is how you cancel it in Rust: nothing runs after the last `.await` it reached, its timer goes with it, and it never finishes. That's why the test sees 10 minutes, not 60. Taxi rank, next, is built on this.

The tempting version of `wash_both` is `let (a, b) = tokio::join!(...); Ok((a?, b?))`, which gives the right error but only after both washes are done: 60 minutes for the test's Towels load. Two awaits, `wash(first).await?` then `wash(second).await?`, are worse, back to the sum of the times.

Both macros need the number of futures written in the code. For a list known only at run time, on one task, the `futures` crate, which Bus tracker brings in, has `join_all`; this challenge goes to tasks instead.

<!-- stage: stretch2 -->
```rust
pub async fn wash_on_tasks(loads: &[Load]) -> Vec<Result<Washed, WashError>> {
    let handles: Vec<_> = loads
        .iter()
        .map(|load| {
            let load = load.clone();
            tokio::spawn(async move { wash(&load).await })
        })
        .collect();

    let mut results = Vec::with_capacity(handles.len());
    for handle in handles {
        results.push(handle.await.unwrap_or_else(|error| Err(crashed(error))));
    }
    results
}

fn crashed(error: JoinError) -> WashError {
    let message = if error.is_panic() {
        panic_message(error.into_panic())
    } else {
        error.to_string()
    };
    WashError::Crashed(message)
}

fn panic_message(payload: Box<dyn Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(message) => *message,
        Err(payload) => match payload.downcast::<&'static str>() {
            Ok(message) => message.to_string(),
            Err(_) => "the wash panicked".to_string(),
        },
    }
}
```

`collect` runs the `map` for every load before the second loop awaits anything, so every task is spawned, and running, before the first handle is awaited. Awaiting the handles in order then costs nothing: by the time the slowest is done, the others are waiting with their results.

The `async move` block owns its clone of the load, and `wash(&load)` borrows it inside the task, where the task can keep it as long as it likes. `tokio::spawn(wash(load))` fails because the future would borrow from the caller's slice, which the caller could free while the task still runs. That's what the `'static` bound protects. The clone is cheap here; for something big to share between tasks, `Arc` from Level 6 does the same job.

A panic inside a task stops only that task. The runtime catches it, prints the message as any panic does, and hands it to whoever awaits the handle, as a `JoinError`. With `join!` the panic would come straight through into `wash_on_tasks` and fail the caller. `downcast` asks the box for a type and gives it back unchanged if it's wrong, which is why the second try works on what the first returned. `JoinError`'s `Display` in current tokio includes the panic's message too, so `error.to_string()` would pass the tests, but it's text for people to read, with the task's id in it; `into_panic` gives you the value itself.

A dropped `JoinHandle` detaches its task, which keeps running with nobody to collect it. That's the gap the next stage closes.

<!-- stage: stretch3 -->
```rust
#[derive(Debug, Default)]
pub struct Launderette {
    washes: JoinSet<Result<Washed, WashError>>,
}

impl Launderette {
    pub fn new() -> Launderette {
        Launderette::default()
    }

    pub fn start(&mut self, load: Load) {
        self.washes.spawn(async move { wash(&load).await });
    }

    pub async fn next_finished(&mut self) -> Option<Result<Washed, WashError>> {
        while let Some(joined) = self.washes.join_next().await {
            match joined {
                Ok(result) => return Some(result),
                Err(error) if error.is_cancelled() => continue,
                Err(error) => return Some(Err(crashed(error))),
            }
        }
        None
    }

    pub fn close(&mut self) {
        self.washes.abort_all();
    }
}
```

A `JoinSet` is a `Vec` of handles that can tell you which one finished first. `join_next` waits on every task in the set at once and gives back whichever is ready, so the order of the results is the order the washes ended in, and the number of tasks is whatever the tests started.

There are three kinds of result to sort. `Ok` is the wash's own result, finished or off balance. A panic is a `JoinError` as in stretch 2, and the same `crashed` function turns it into a `WashError`. A cancelled task is the one kind nobody asked for: it's what `abort_all` leaves behind, so the loop goes round again, and ends on `None` once the set is empty.

`abort_all` doesn't wait and doesn't empty the set. Each task is marked to stop, and the next time the runtime gets to it, it drops the task's future at the last `.await` it reached, as `try_join!` dropped one in stretch 1. A task that had already finished isn't touched, so its result is still in the set. Replacing the set with a new one in `close` also stops the washes, since dropping a `JoinSet` aborts its tasks, but it throws away the two finished washes in the last test. `detach_all` empties the set without stopping anything, and the count of tasks still alive catches it.

The trouble with a dropped `JoinHandle` was that nobody owned the task. A `JoinSet` owns its tasks: they can't outlive it, so a `Launderette` going out of scope leaves no machines running. Tying tasks to an owner like this is often called structured concurrency. Taxi rank, next, stops tasks from outside, with a token they all watch.
