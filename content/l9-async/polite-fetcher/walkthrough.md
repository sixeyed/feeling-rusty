<!-- stage: core -->
A future is a description of work, not work in progress. Awaiting each request inside the loop would poll them one at a time, which is sequential fetching with extra syntax. So the loop only builds the requests and hands each to a task, and the waiting happens afterwards.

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

`fetch(url.to_string())` runs in the caller's loop, not inside the task. It builds the request's future and nothing more, and that future owns everything it needs, so it's `Send + 'static` and can go straight onto a task. Nothing borrows from `urls`, and `fetch` itself never leaves the function. Calling `fetch` inside the `async move` block would move the function into the first task, which is the E0382 in the brief.

`F` and `Fut` are what a function that makes futures needs. The caller's closure has a type nobody can name, and so does the `async` block it returns; `F: Fn(String) -> Fut` ties them together, and the compiler builds a copy of `fetch_all` for each pair it's called with, as it does for any generic function. The tests call it with a closure returning an `async` block and with the fake server's function, whose futures are boxed, and to `fetch_all` each is just a `Fut`. Taking a `Box<dyn Fn ...>` instead would let you keep fetch functions of different types in one list, at the price of boxing every call.

Since Rust 1.85 there are async closures and the `AsyncFn` traits, and `F: AsyncFn(String) -> Result<String, FetchError>` reads more simply. But stable Rust has no way yet to say that the future an `AsyncFn` returns is `Send`, which a spawned task needs, so code that spawns keeps the two parameters.

The rest is Launderette's `JoinSet`. It gives results in the order they finish, so each task returns its index with its result, and a `Vec<Option<_>>` with a place for every URL puts them back in input order.

<!-- stage: stretch1 -->
The simple-looking approach is to cut the URLs into chunks of `n` and run a chunk at a time. It keeps to the limit, but one slow request stalls its whole chunk while other slots sit idle, which is what the `a_free_slot_is_reused_straight_away` test catches. A semaphore gives a sliding window instead: every task is spawned at once, and each waits its turn for a permit.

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

The permit is a guard, like a `MutexGuard`: the slot is held for as long as the permit lives. Binding it to `_slot` keeps it alive to the end of the block; binding it to plain `_` would drop it on the spot, and the limit would silently do nothing. That one character is the classic mistake in this stage.

The waiting is inside the task, not in the loop. A loop that awaited a permit before each `spawn` would pass this stage too, with `acquire_owned`, which gives a permit that owns a clone of the `Arc` and can be moved into the task. But then the caller does the queueing, a task can't give its slot back between attempts in stretch 2, and in stretch 3 the caller is stuck in that loop when the shutdown comes.

Tokio's semaphore is fair: permits are given out in the order they were asked for. So tasks start in input order, and a permit freed by any task goes straight to the next in line.

`acquire` only fails once the semaphore is closed, which this code never does, hence the `expect`. `Semaphore::new(0)` would leave every task waiting for ever, so the builder clamps the limit, and `MAX_PERMITS` as the default means "no limit" needs no special case. Moving `fetch` into an `Arc` and calling it inside the task isn't needed yet, but it means a request isn't even built until it has a slot, and the next stage needs it.

<!-- stage: stretch2 -->
Retrying means calling `fetch` again, so each task now needs the function, not one future. The `Arc<F>` from the last stage provides that. The work for one URL is clearer as two small async methods: one attempt, and a loop around it.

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

`Fetcher` gains `timeout: Option<Duration>`, `retries: u32` and `backoff: Duration`, each with a builder method. The `timeout` call is Taxi rank's core again: if the timer wins, the request's future is dropped, and `unwrap_or(Err(FetchError::Timeout))` folds `Elapsed` into the result type. The helpers' bounds are looser than `fetch_all`'s, because they only call `fetch` and await its futures; nothing in them is spawned.

Scope does the work for the slot rule. The permit lives inside `attempt`, so it's released before the retry loop sleeps. Acquire it in the outer function and a failing endpoint would hold a slot through all its backoff, with healthy requests queueing behind it, which is what the last test catches. The timeout starts after the slot is acquired, so time spent queueing doesn't count against a request.

The arm `Err(_) if retries_left > 0` retries, and everything else, success or final failure, is returned as it is. That gives "no sleep after the last attempt" and "report the last error" without any more branches. `saturating_mul` stops a long run of retries overflowing `Duration`, where `*` would panic.

Real clients add two things the tests leave out. A ceiling on the pause, so the tenth retry doesn't wait for hours. And *jitter*, a random spread on each pause: when a server falls over, every client using it fails at the same moment, and with exact doubling they'd all come back at the same moments too. Some failures shouldn't be retried at all, such as a 404, which will be just as missing next time; a real `FetchError` would say which kind it was.

<!-- stage: stretch3 -->
Cancelling in async Rust isn't a signal sent into a task: it's the decision to stop polling it and drop it. So the job is to notice the shutdown, then make sure everything has been dropped before returning.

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

`join_next` is cancel safe, as tokio's documentation says, so losing the race to `shutdown` and being made again next round loses no result. `shutdown` is the opposite case: it has to be the same future every round, or a `sleep` of 500ms would start again from nothing each time a task finished. That's why it's pinned and lent with `&mut`. The `None` arm matters too: with `Some(joined)` as the pattern, an empty set disables the branch, and with `pending()` as the shutdown the loop has nothing left to wait for.

`abort_all` marks every task to stop. Each stops at whatever `.await` it's waiting on, for a slot, mid-request or in a backoff sleep, and its future is dropped, request and all. The drain afterwards does two jobs. It waits until the tasks have really gone, since an aborted task's future is only dropped once the runtime gets to it: return without draining and `cancelled_requests_really_stop` finds a request still in flight. And a task that finished at the same instant as the shutdown still gets its result recorded.

Every slot starts as `None`, so "anything we never heard from" becomes `Cancelled` in one place, and the three kinds of unfinished work need no handling of their own.

Taxi rank stopped its bookings with a `CancellationToken`, which asks a task to stop and leaves the task to decide how. Here the fetcher owns its tasks and they have nothing to tidy up, so stopping them from outside is enough. One thing to avoid is a shared `AtomicBool` that tasks check now and then: it can't interrupt a request that's already hanging.
