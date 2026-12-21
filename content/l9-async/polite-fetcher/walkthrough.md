<!-- stage: core -->
A future is a description of work, not work in progress. `fetch(url)` returns one and nothing happens until it is polled. Awaiting each future in a loop polls them one at a time, which is sequential fetching with extra syntax. To overlap them, hand each one to the runtime with `spawn`, then collect the results.

```rust
pub async fn fetch_all<F, Fut>(&self, urls: &[&str], fetch: F) -> Vec<Outcome>
where
    F: Fn(String) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<String, FetchError>> + Send + 'static,
{
    let mut tasks = JoinSet::new();
    for (index, url) in urls.iter().enumerate() {
        let request = fetch(url.to_string());
        tasks.spawn(async move { (index, request.await) });
    }

    let mut results = vec![None; urls.len()];
    while let Some(joined) = tasks.join_next().await {
        let (index, result) = joined.expect("fetch task panicked");
        results[index] = Some(result);
    }

    urls.iter()
        .zip(results)
        .map(|(url, result)| Outcome {
            url: url.to_string(),
            result: result.expect("every task reports exactly once"),
        })
        .collect()
}
```

`JoinSet` is a bag of spawned tasks. `join_next` yields them as they complete, so the fastest comes out first. Each task returns its index alongside its result, and the results are slotted into a pre-sized `Vec<Option<_>>`. That is what restores input order.

The alternative is a `Vec<JoinHandle<_>>` awaited in order, the async twin of joining threads in level 6. It works here. `JoinSet` earns its place later: it aborts its tasks when dropped and lets you react to whichever finishes next, both of which the cancellation stage needs.

The trait bounds are the async version of a `move` closure for a thread. A spawned task may run on another thread and outlive the caller, so its future must be `Send + 'static`. `Fut` is a second generic parameter because every closure's future has its own unnameable type; `F: Fn(String) -> Fut` ties the two together without boxing.

`join_next` returns `Err` only if the task panicked or was aborted. A panic in the caller's fetch function is a bug, so passing it on is reasonable.

<!-- stage: stretch1 -->
The simple-looking approach is to cut the URLs into chunks of `n` and run a chunk at a time. It respects the limit, but one slow request stalls its whole chunk while other slots sit idle, which is what the `a_free_slot_is_reused_straight_away` test catches. A semaphore gives you a sliding window instead: all tasks are spawned at once and each waits its turn for a permit.

```rust
#[derive(Debug, Clone)]
pub struct Fetcher {
    max_concurrent: usize,
}

impl Default for Fetcher {
    fn default() -> Self {
        Fetcher {
            max_concurrent: Semaphore::MAX_PERMITS,
        }
    }
}

/// Allows at most `limit` requests in flight at once. Zero is treated as one.
pub fn max_concurrent(mut self, limit: usize) -> Self {
    self.max_concurrent = limit.clamp(1, Semaphore::MAX_PERMITS);
    self
}

// in fetch_all
let fetch = Arc::new(fetch);
let slots = Arc::new(Semaphore::new(self.max_concurrent));

let mut tasks = JoinSet::new();
for (index, url) in urls.iter().enumerate() {
    let fetch = Arc::clone(&fetch);
    let slots = Arc::clone(&slots);
    let url = url.to_string();
    tasks.spawn(async move {
        let _slot = slots.acquire().await.expect("the semaphore is never closed");
        (index, fetch(url).await)
    });
}
```

The permit is an RAII guard, like a `MutexGuard`. Binding it to `_slot` keeps it alive to the end of the block; binding it to plain `_` would drop it on the spot and the limit would silently do nothing. That one character is the classic mistake in this stage.

Tokio's semaphore is fair: waiters get permits in the order they asked. Tasks therefore start in input order, and a permit freed by any task goes straight to the next in line.

`acquire` only fails if the semaphore has been closed, which this code never does, hence the `expect`. `Semaphore::new(0)` would leave every task waiting forever, so the builder clamps the limit. `MAX_PERMITS` as the default means "no limit" needs no special case.

The builder takes `self` by value and returns it, so calls chain: `Fetcher::new().max_concurrent(2)`. Moving `fetch` into an `Arc` and calling it inside the task isn't required yet, but it means the request isn't even created until there is a slot for it, and the next stage needs it anyway.

<!-- stage: stretch2 -->
Retrying means calling `fetch` again, so each task now needs the function, not a single future. The `Arc<F>` from the last stage provides that. The per-URL logic is clearer as two small async methods: one attempt, and a loop around it.

```rust
/// Attempts one URL until it succeeds or the retries run out.
async fn fetch_with_retries<F, Fut>(
    &self,
    url: &str,
    fetch: &F,
    slots: &Semaphore,
) -> Result<String, FetchError>
where
    F: Fn(String) -> Fut,
    Fut: Future<Output = Result<String, FetchError>>,
{
    let mut retries_left = self.retries;
    let mut pause = self.backoff;
    loop {
        match self.attempt(url, fetch, slots).await {
            Err(_) if retries_left > 0 => {
                retries_left -= 1;
                sleep(pause).await;
                pause = pause.saturating_mul(2);
            }
            done => return done,
        }
    }
}

/// Makes one request, holding a concurrency slot only while it is in flight.
async fn attempt<F, Fut>(
    &self,
    url: &str,
    fetch: &F,
    slots: &Semaphore,
) -> Result<String, FetchError>
where
    F: Fn(String) -> Fut,
    Fut: Future<Output = Result<String, FetchError>>,
{
    let _slot = slots
        .acquire()
        .await
        .expect("the semaphore is never closed");
    let request = fetch(url.to_string());
    match self.timeout {
        Some(limit) => timeout(limit, request)
            .await
            .unwrap_or(Err(FetchError::Timeout)),
        None => request.await,
    }
}

// the task body in fetch_all
let fetcher = self.clone();
tasks.spawn(async move {
    let result = fetcher.fetch_with_retries(&url, &*fetch, &slots).await;
    (index, result)
});
```

`Fetcher` gains `timeout: Option<Duration>`, `retries: u32` and `backoff: Duration`, each with a builder method.

`timeout` races a future against a timer. If the timer wins, the future is dropped, and in async Rust dropping a future *is* cancelling it: it simply never gets polled again. `unwrap_or(Err(FetchError::Timeout))` folds the `Elapsed` case into the result type.

Scope does the work for the slot rule. The permit lives inside `attempt`, so it is released before the retry loop sleeps. Acquire it in the outer function and a failing endpoint would occupy a slot through all of its backoff, blocking healthy requests behind it. The timeout starts after the slot is acquired, so time spent queueing doesn't count against a request.

The match arm `Err(_) if retries_left > 0` retries; everything else, success or final failure, is returned as it is. That gives "no sleep after the last attempt" and "report the last error" without extra branches. `saturating_mul` stops a long retry chain overflowing `Duration`.

`std::thread::sleep` here would block a runtime thread, and on the tests' single-threaded paused clock it would freeze everything for real.

<!-- stage: stretch3 -->
Cancellation in async Rust isn't a signal you send into a task; it is the decision to stop polling it. So the job is to notice the shutdown and then make sure everything is dropped.

```rust
pub async fn fetch_all<F, Fut>(&self, urls: &[&str], fetch: F) -> Vec<Outcome>
where
    F: Fn(String) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<String, FetchError>> + Send + 'static,
{
    self.fetch_until(urls, fetch, std::future::pending()).await
}

// in fetch_until, after spawning the tasks exactly as before
let mut results: Vec<Option<Result<String, FetchError>>> = vec![None; urls.len()];
let mut record = |joined: Result<(usize, Result<String, FetchError>), JoinError>| {
    match joined {
        Ok((index, result)) => results[index] = Some(result),
        // A panic in the fetch function is a bug: pass it on.
        Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
        // Aborted by us; the slot stays empty and becomes `Cancelled`.
        Err(_) => {}
    }
};

tokio::pin!(shutdown);
loop {
    tokio::select! {
        joined = tasks.join_next() => match joined {
            Some(joined) => record(joined),
            None => break,
        },
        () = &mut shutdown => {
            tasks.abort_all();
            // Aborting is a request. Wait until every task has really
            // stopped, keeping any result that was already in.
            while let Some(joined) = tasks.join_next().await {
                record(joined);
            }
            break;
        }
    }
}

urls.iter()
    .zip(results)
    .map(|(url, result)| Outcome {
        url: url.to_string(),
        result: result.unwrap_or(Err(FetchError::Cancelled)),
    })
    .collect()
```

`select!` polls both branches and runs the body of whichever completes first; the other future is dropped. That is fine for `join_next()`, which is safe to drop and call again, but `shutdown` must survive from one loop iteration to the next. Passing `&mut shutdown` lends it to `select!` instead of giving it away, and `tokio::pin!` is what makes a `&mut` to an arbitrary future pollable.

`abort_all` marks the tasks for cancellation. Each one stops at its next `.await`, wherever that is: waiting for a slot, mid-request or in a backoff sleep. The task's future is then dropped, which drops the request inside it. Draining `join_next` afterwards matters for two reasons. It waits until the tasks have actually gone, so nothing is still running when the function returns. And a task that finished at the same instant as the shutdown still gets its result recorded instead of being written off.

Because every slot starts as `None`, "anything we never heard from" becomes `Cancelled` in one place, and the three kinds of unfinished work need no separate handling.

`fetch_all` is now `fetch_until` with a shutdown that never arrives. `std::future::pending()` is a future that is never ready, so that branch never fires.

Two things to avoid: returning from the shutdown branch without aborting, which relies on `JoinSet`'s drop to clean up and can leave requests running a little after you return; and a shared `AtomicBool` that tasks check now and then, which can't interrupt a request that is already hanging.
