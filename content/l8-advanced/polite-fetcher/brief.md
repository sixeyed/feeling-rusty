Your status page checks a few dozen endpoints. Fetching them one after another is too slow, and fetching them all at once with no limits gets you rate-limited. Build a `Fetcher` that does it concurrently and politely. There is no real network: the caller passes in a `fetch` function that turns a URL into a future, and the tests supply one that sleeps on tokio's paused clock, so every timing is exact and the tests run in milliseconds.

<!-- stage: core -->
Fetch a batch of URLs concurrently.

`FetchError`, `Outcome` and an empty `Fetcher` are in the starter. Fill in:

```rust
impl Fetcher {
    pub fn new() -> Self

    pub async fn fetch_all<F, Fut>(&self, urls: &[&str], fetch: F) -> Vec<Outcome>
    where
        F: Fn(String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String, FetchError>> + Send + 'static,
}
```

- Call `fetch` once per URL and run the resulting futures concurrently as tokio tasks, so three requests of 100ms, 200ms and 300ms take 300ms in total.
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

The bounds on `F` and `Fut` are there so the function and its futures can be moved into spawned tasks. They stay the same in every stage.

<!-- stage: stretch1 -->
Thirty requests at once is rude. Add a builder method that caps how many are in flight.

```rust
impl Fetcher {
    pub fn max_concurrent(self, limit: usize) -> Self
}
```

- With a limit of `n`, at most `n` calls to `fetch` are running at any moment.
- When one request finishes, the next waiting one starts immediately. Don't work in fixed batches: one slow request should tie up one slot, not hold back the whole group.
- A limit of `0` makes no sense; treat it as `1`.
- `Fetcher::new()` with no limit set behaves as before: everything at once.
- Outcomes are still in input order.

```rust
let fetcher = Fetcher::new().max_concurrent(2);
// six 100ms requests now take 300ms, two at a time
```

You will need somewhere to keep the setting, so `Fetcher` grows its first field. It derives `Clone`, which is handy for getting settings into tasks.

<!-- stage: stretch2 -->
Some endpoints hang and some fail now and then. Add a per-request timeout and retries with exponential backoff.

```rust
impl Fetcher {
    pub fn timeout(self, limit: Duration) -> Self
    pub fn retries(self, max_retries: u32, backoff: Duration) -> Self
}
```

`Duration` is `std::time::Duration`.

- **Timeout**: each attempt gets `limit` from the moment `fetch` is called. If it hasn't answered by then, drop the request's future and count the attempt as `Err(FetchError::Timeout)`. No timeout is the default.
- **Retries**: when an attempt fails (with `Failed` or `Timeout`), try again, up to `max_retries` extra attempts. So `retries(2, ..)` means at most three calls to `fetch` for a URL. A success is never retried. The default is no retries.
- **Backoff**: sleep `backoff` before the first retry, twice that before the second, twice again before the third, and so on. No sleep after the final attempt.
- If every attempt fails, the outcome carries the error from the last one.
- A request that is sleeping between attempts must not hold one of the `max_concurrent` slots. A slot is for a request that is actually in flight.

```rust
let fetcher = Fetcher::new()
    .timeout(Duration::from_secs(1))
    .retries(3, Duration::from_millis(100));
// a URL that keeps failing instantly is tried at 0ms, 100ms, 300ms and 700ms
```

Use `tokio::time` for sleeping and timing out, never `std::thread::sleep`.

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
- Cancelled work must really stop: in-flight request futures are dropped, and nothing is fetched or retried after `fetch_until` returns.
- If `shutdown` never completes, you get the same answer as `fetch_all`. Keep `fetch_all` working; it can now be a one-line call to `fetch_until`.

```rust
let outcomes = fetcher
    .fetch_until(&urls, fetch, tokio::time::sleep(Duration::from_secs(5)))
    .await;
// anything not finished after five seconds is Err(FetchError::Cancelled)
```

`shutdown` can be any future: a sleep, a `oneshot` receiver wrapped in an async block, Ctrl-C.
