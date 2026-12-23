Your status page checks a few dozen endpoints. Fetching them one after another is too slow, and fetching them all at once with no limits gets you rate-limited. Over four stages you'll build a `Fetcher` that fetches concurrently and then politely: only so many at a time, a time limit and retries for every request, and a clean stop when it's told.

There is no real network. The caller passes in a `fetch` function that turns a URL into a future, and the `Fetcher` decides when to call it. `Cargo.toml` already has `tokio`, with the `macros`, `rt`, `sync` and `time` features, and `test-util` for the tests. Until your code uses it, cargo warns "unused dependency `tokio`". Leave it in.

**The tests.** As in Launderette and Taxi rank, every test runs under `#[tokio::test(start_paused = true)]`, so a 100ms request takes exactly 100ms on tokio's clock and no time at all in real time. Their `fetch` function is a fake server in `tests/common/mod.rs`, where the URL says how it behaves: `ok/100` answers after 100ms, `fail/10` fails after 10ms, `flaky/2/0` fails twice and then works, and anything after a `#` is ignored, so `ok/100#a` and `ok/100#b` are two URLs that behave alike. It counts the calls to each URL and the requests in flight. Its futures are boxed, as `Pin<Box<dyn Future<Output = ...> + Send>>`, which is just one more future type your code accepts; Egg timer, later in this level, is where `Pin` is explained. Every test waits for your fetcher with an hour's limit: if your code would wait for ever, the paused clock jumps straight to the hour and the test fails at once with "still waiting after an hour for fetch_all to return".

<!-- stage: core -->
Fetch a batch of URLs concurrently.

**A function that makes futures.** Every `async` block and every `async fn` has a future type of its own, one you can't write down. So a function that takes something that *makes* futures needs two type parameters: one for the function, and one for the future it returns, tied together by the function's bound. Here's one that brews two pots of tea from whatever brewing function it's given:

```rust
use std::future::Future;

async fn brew_two<F, Fut>(brew: F) -> (String, String)
where
    F: Fn(u32) -> Fut,
    Fut: Future<Output = String>,
{
    (brew(1).await, brew(2).await)
}

let pots = brew_two(|cup: u32| async move { format!("cup {cup}") }).await;
```

A closure that returns an `async` block, the name of an `async fn` and a function that returns a boxed future all fit, and nothing needs boxing on your side. Calling `brew(1)` only builds a future; the tea is brewed when it's awaited.

`FetchError`, `Outcome` and an empty `Fetcher` are in the starter. Fill in `fetch_all`:

```rust
impl Fetcher {
    pub fn new() -> Self

    pub async fn fetch_all<F, Fut>(&self, urls: &[&str], fetch: F) -> Vec<Outcome>
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String, FetchError>> + Send + 'static,
}
```

- Call `fetch` once per URL and run the requests concurrently as tokio tasks, so three requests of 100ms, 200ms and 300ms take 300ms in total.
- Return one `Outcome { url, result }` per URL **in the order of `urls`**, whichever finishes first.
- A failed request is just an outcome with an `Err`; it doesn't affect the others.
- An empty slice returns an empty `Vec` without calling `fetch`.

```rust
let outcomes = Fetcher::new()
    .fetch_all(&["a", "b"], |url: String| async move { Ok(url.to_uppercase()) })
    .await;
assert_eq!(outcomes[0].url, "a");
assert_eq!(outcomes[1].result, Ok("B".to_string()));
```

`Fut` is `Send + 'static` because each request goes on a task of its own, as Launderette's washes did. `F` is `Send + Sync + 'static` because later stages share the function between tasks. The bounds stay the same in every stage, and so does the rest of the signature: if you call `fetch` inside a spawned `async move` block, rustc stops with **E0382** "use of moved value: `fetch`", "value moved here, in previous iteration of loop", and suggests constraining `F` with `Clone`. Don't: the fake server's function isn't `Clone`, so the tests wouldn't build. A URL borrowed from `urls` inside a task gives **E0521** "borrowed data escapes outside of method", as in Launderette.

Collect the results with `join_next().await`. A loop that checks `try_join_next` and yields never lets the paused clock move on, so the tests don't fail with a message: they stop answering, and the runner ends the stage when its 30-second limit runs out. On the starter every test fails with "not yet implemented: fetch 2 urls at the same time" (with its own count).

<!-- stage: stretch1 -->
Thirty requests at once is rude. Add a builder method that caps how many are in flight.

**A semaphore.** `tokio::sync::Semaphore` is a counter of permits. `Semaphore::new(n)` starts with `n`, and `acquire().await` waits until one is free and gives `Ok(permit)`, or `Err(AcquireError)` if the semaphore has been closed, which nothing here does. Holding the permit is holding a slot; dropping it gives the slot back. Tasks share one semaphore through an `Arc`. Here it is on a car park with three spaces:

```rust
use std::sync::Arc;
use tokio::sync::Semaphore;

let spaces = Arc::new(Semaphore::new(3));
for car in cars {
    let spaces = Arc::clone(&spaces);
    tokio::spawn(async move {
        let _space = spaces.acquire().await.expect("the car park never closes");
        park(car).await;
    });   // `_space` is dropped when the task ends, and the space is free again
}
```

Add:

```rust
impl Fetcher {
    pub fn max_concurrent(self, limit: usize) -> Self
}
```

- With a limit of `n`, at most `n` calls to `fetch` are running at any moment.
- When one request finishes, the next waiting one starts at once. Don't work in fixed batches: one slow request should tie up one slot, not hold back the whole group.
- A limit of `0` makes no sense; treat it as `1`. `Semaphore::new(0)` never gives out a permit, so a fetcher with no slots waits for ever, and that test fails with "the fetcher never finished: are there zero slots to wait for?". `Semaphore::new` panics above `Semaphore::MAX_PERMITS`.
- `Fetcher::new()` with no limit set behaves as before: everything at once.
- Outcomes are still in input order.

```rust
let fetcher = Fetcher::new().max_concurrent(2);
// six 100ms requests now take 300ms, two at a time
```

You will need somewhere to keep the setting, so `Fetcher` grows its first field. It derives `Clone`, which is handy for getting settings into tasks. The field's default must mean no limit, not zero: keep the starter's `#[derive(Default)]` and a `usize` starts at 0, and every test without a limit fails with "still waiting after an hour for fetch_all to return".

Each stretch adds methods, and until a method exists the stage's tests stop with **E0599**, such as "no method named `max_concurrent` found for struct `Fetcher` in the current scope".

The tests count the requests in flight and time the batch, so they see the limit but not how you keep it: a pool of `n` worker tasks taking URLs from a shared queue would pass them. This stage is about the semaphore, so use one. Stretch 2 needs a slot that's given back between one attempt and the next, which a pool of workers doesn't give you.

<!-- stage: stretch2 -->
Some endpoints hang and some fail now and then. Add a time limit for each attempt, and retries with exponential backoff.

**Backoff.** A server that's failing is often a server that's overloaded, and a client that retries at once adds to the load. Exponential backoff waits before each retry, and twice as long each time, so a short blip costs a moment and a struggling server gets room to recover. A cap on retries means a dead endpoint isn't tried for ever.

```rust
impl Fetcher {
    pub fn timeout(self, limit: Duration) -> Self
    pub fn retries(self, max_retries: u32, backoff: Duration) -> Self
}
```

`Duration` is `std::time::Duration`.

- **Timeout**: each attempt gets `limit` from the moment `fetch` is called. If it hasn't answered by then, drop the request's future and count the attempt as `Err(FetchError::Timeout)`. `tokio::time::timeout`, from Taxi rank, does the dropping. No timeout is the default.
- **Retries**: when an attempt fails (with `Failed` or `Timeout`), try again, up to `max_retries` extra attempts. So `retries(2, ..)` means at most three calls to `fetch` for a URL. A success is never retried. The default is no retries.
- **Backoff**: sleep `backoff` before the first retry, twice that before the second, twice again before the third, and so on. No sleep after the final attempt.
- If every attempt fails, the outcome carries the error from the last one.
- A request that is sleeping between attempts must not hold one of the `max_concurrent` slots. A slot is for a request that is actually in flight.

```rust
let fetcher = Fetcher::new()
    .timeout(Duration::from_secs(1))
    .retries(3, Duration::from_millis(100));
// a URL that keeps failing at once is tried at 0ms, 100ms, 300ms and 700ms
```

Sleep with `tokio::time::sleep`. `std::thread::sleep` compiles without a word, but it blocks the one thread the tests run on and tokio's paused clock never sees it: here the timings come out short ("left: 0, right: 700"), and in stretch 3, where a request backs off for seconds at a time, the tests stop answering until the runner ends the stage at its 30-second limit.

<!-- stage: stretch3 -->
When the service is shutting down, the fetcher should stop promptly, report what it has, and leave nothing running behind it.

```rust
impl Fetcher {
    pub async fn fetch_until<F, Fut, S>(&self, urls: &[&str], fetch: F, shutdown: S) -> Vec<Outcome>
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String, FetchError>> + Send + 'static,
        S: Future<Output = ()>,
}
```

- It behaves exactly like `fetch_all` (limit, timeout and retries included) until the `shutdown` future completes.
- When `shutdown` completes, return straight away. URLs that already have a result keep it. Every other URL gets `Err(FetchError::Cancelled)`, whether it was in flight, waiting for a slot, or sleeping before a retry.
- Cancelled work must really stop: in-flight request futures are dropped by the time `fetch_until` returns, and nothing is fetched or retried after it.
- If `shutdown` never completes, you get the same answer as `fetch_all`. Keep `fetch_all` working; it can now be a one-line call to `fetch_until` with `std::future::pending()`, a future that never finishes.

```rust
let outcomes = fetcher
    .fetch_until(&urls, fetch, tokio::time::sleep(Duration::from_secs(5)))
    .await;
// anything not finished after five seconds is Err(FetchError::Cancelled)
```

`shutdown` can be any future: a sleep, a `oneshot` receiver wrapped in an `async` block, Ctrl-C. You'll wait on it and on the next task in a `select!` loop, as Taxi rank's dispatcher did, and stop the tasks with `abort_all`, as Launderette closed its shop.

**Lending a future to every round.** The loop needs the same `shutdown` future in every round of `select!`, so lend it with `&mut` rather than moving it in. A `&mut` to a future is itself a future only if the future is `Unpin`, free to move in memory, or *pinned*, promised never to move again. A `oneshot::Receiver`, like Taxi rank's, is `Unpin`, so `&mut` of one is already a future; a `Sleep` or an `async` block isn't, and `S` could be either. `tokio::pin!` pins a future where it stands:

```rust
let alarm = tokio::time::sleep(Duration::from_secs(60));
tokio::pin!(alarm);
loop {
    tokio::select! {
        () = &mut alarm => break,
        egg = hen.lay() => basket.push(egg),
    }
}
```

Without it, rustc stops with **E0277** "`S` cannot be unpinned" and "`&mut S` is not a future", and suggests the `pin!` macro, which in `std::pin` works as well as `tokio::pin!` (`let mut shutdown = std::pin::pin!(shutdown);`). It also suggests adding `Unpin` to `S`'s bound. Don't: the tests pass a `sleep` and an `async` block, neither is `Unpin`, and they stop building with "`PhantomPinned` cannot be unpinned".

If the branch for the tasks has the pattern `Some(joined)`, `select!` disables it once the set is empty, and with a shutdown that never comes there's nothing left to wait for: the tests fail with "still waiting after an hour for fetch_until to return", or `fetch_all`.
