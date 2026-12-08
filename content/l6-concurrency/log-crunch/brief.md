Last night's access log is too big to chew through on one core. The lines have already been split into chunks; your job is to crunch them on several threads and bring the answers back together. Each line looks like `GET /orders 200 35` (method, path, status, milliseconds), and the starter has `Entry::parse`, `Stats` and a single-threaded `crunch_chunk` to build on.

This is the last challenge of Level 6, and every threading tool it needs is one you've met: threads and join handles, locks, channels, atomics and scoped threads. What's new is putting them together, and often choosing which to use.

<!-- stage: core -->
First, every chunk on a thread of its own:

```rust
pub fn crunch_chunks(chunks: Vec<Vec<String>>) -> Vec<ChunkReport>
pub fn total(reports: &[ChunkReport]) -> Stats
```

`ChunkReport` is in the starter: `{ stats: Stats, thread: ThreadId }`.

- `crunch_chunks` runs `crunch_chunk` on each chunk, on a thread of its own and never the caller's, and starts every thread before it waits for any. Each report records the id of the thread that crunched it.
- Reports come back in chunk order, whichever thread finishes first. No chunks means no threads and an empty `Vec`.
- `total` merges the stats from every report (`Stats::merge` is there to help).

That's Pizza ovens' `bake_all`. A thread per chunk is fine for three chunks and wasteful for three thousand, so the cruncher also has a pool: a fixed number of worker threads that share the chunks out between them.

```rust
pub fn crunch_pool(chunks: Vec<Vec<String>>, workers: usize, started: fn()) -> Vec<ChunkReport>
```

- It starts at most `workers` threads; `0` workers counts as `1`. No chunks gives an empty `Vec`.
- Every worker calls `started()` once, on its own thread, after it has taken its first chunk and before it crunches it; a worker that finds no chunk left never calls it. It's a signal for the tests, like Pizza ovens' `ready`. Outside them it's `|| {}`.
- The workers run at the same time, and between them they crunch every chunk exactly once. Which worker gets which chunk is up to you.
- The reports come back in chunk order, each with the id of the worker that crunched that chunk, so several reports share a thread.

```rust
let reports = crunch_pool(six_chunks, 2, || {});
reports.len()                 // 6, in chunk order
// at most two different `thread` ids among them
```

The pool's tests run it on a thread of their own and wait up to two seconds, failing with "still waiting after 2 seconds for a pool of two workers crunching six chunks: is a worker waiting for a chunk that will never come?", or "the thread running ... panicked before answering". In one of the two, `started` waits at a `Barrier` until three workers have called it, each holding its first chunk: "... for three workers that each wait until all three have started: are all three workers running at the same time, or is one holding on to something the others need while it crunches?" Each also says what was wrong if it gets an answer, such as "two workers should mean two threads at most, not 6".

A `thread::spawn` closure that borrows the pool's own variables gets Pizza ovens' E0373, or E0597 inside a `map`; a `move` closure in a `map` that takes a value every worker needs gets Harbour's E0507. One error is new: **E0499** "cannot borrow `reports` as mutable more than once at a time", with "`reports` was mutably borrowed here in the previous iteration of the loop", if several scoped threads write into one `Vec`.

<!-- stage: stretch1 -->
Ops keep a running count of status codes for the whole day, and they want this log added to it. The caller holds the tally, and every worker updates the same map.

```rust
pub fn tally_statuses(chunks: Vec<Vec<String>>, tally: Arc<Mutex<HashMap<u16, usize>>>)
```

- One thread per chunk again. Each worker counts the status of every line that parses; lines that don't parse are left out.
- Counts already in the tally stay, and yours are added on top.
- Ops' dashboard reads the tally while the crunch runs, and must only ever see whole chunks: a chunk's counts all go in at once, never a line at a time.
- Don't return until every worker has finished. By then the only `Arc` left is the caller's.

```rust
let tally = Arc::new(Mutex::new(HashMap::from([(200, 100)])));
tally_statuses(vec![vec!["GET / 200 1".to_string()]], Arc::clone(&tally));
assert_eq!(tally.lock().unwrap()[&200], 101);
```

No test can catch the dashboard looking at half a chunk, because none can stop a worker part-way. The rule holds all the same.

Each test runs `tally_statuses` on a thread of its own and waits up to two seconds: "still waiting after 2 seconds for the status tally: is a thread holding the tally's lock while it waits for another?" One counts the `Arc`s afterwards: "every clone handed to a worker should be dropped by the time the function returns".

Make the clone for a worker inside its `move` closure and you get **E0382** "the type `Arc` does not implement `Copy`", with "value moved into closure here, in previous iteration of loop" and the note "consider using `Arc::clone`". In a `map` it's core's E0507.

<!-- stage: stretch2 -->
The on-call engineer doesn't want to wait for the totals. They want each server error (status 500 and up, `Entry::is_error`) the moment a worker finds it.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorHit {
    pub chunk: usize,   // index of the chunk the line came from
    pub entry: Entry,
}

pub fn stream_errors(chunks: Vec<Vec<String>>) -> Receiver<ErrorHit>
```

- One worker per chunk. Return the receiver straight away, without waiting for the workers.
- Each worker sends an `ErrorHit` for every server error in its chunk, in line order. Hits from different chunks interleave however the threads run.
- The channel closes once every worker has finished, so that `for hit in rx` ends: when there are no errors, and when there are no chunks, too.

Then the pager. Page someone forty times about one broken endpoint and they switch the pager off, so:

```rust
pub fn page_errors(chunks: Vec<Vec<String>>) -> Receiver<ErrorHit>
```

- It returns straight away, and its channel closes once the whole log has been searched, as `stream_errors`'s does.
- Each path with a server error is paged once, with the first hit on it to be found, and nothing more is sent about that path. Within a chunk, first means first in line order. Between chunks it's whichever worker gets there first, and that can change from run to run.

```rust
let pages: Vec<ErrorHit> = page_errors(vec![
    vec!["GET /a 503 1".to_string(), "GET /a 500 2".to_string()],
    vec!["GET /b 502 3".to_string()],
]).iter().collect();
// two pages, in either order: /a's 503, and /b's 502
```

The tests read each channel on a thread of their own until it closes, and wait up to two seconds: "still waiting after 2 seconds for the error stream: is a Sender still alive somewhere?", or "for the pager". They compare hits from different chunks only once sorted, or one chunk at a time. The pager's say what was wrong, such as "eight chunks failing on /busy should page once, not 400 times".

Keep a hit's path and then send the hit, and you may meet **E0382** "use of partially moved value: `hit`", with "value partially moved here" and the note "partial move occurs because `hit.entry.path` has type `String`, which does not implement the `Copy` trait".

<!-- stage: stretch3 -->
So far every worker has owned its chunk, and the caller had to give the lines away. Now the log stays where it is: find the slowest request in a borrowed slice, and hand back a reference to the caller's own line.

Some paths are slow on purpose (exports, reports), so the cruncher keeps a list of paths to ignore. Every worker reads it on every search, and it changes rarely; no worker should wait for another just to read it.

```rust
pub struct Cruncher { /* the ignored paths */ }

impl Cruncher {
    pub fn new() -> Self
    pub fn ignore(&self, path: &str)
    pub fn is_ignored(&self, path: &str) -> bool
    pub fn slowest<'a>(&self, lines: &'a [String], workers: usize) -> Option<&'a str>
}
```

- `ignore` takes `&self`, not `&mut self`, and one `Cruncher` can be shared between threads.
- `slowest` splits `lines` into at most `workers` contiguous pieces and searches each on a thread of its own. Treat `workers == 0` as `1`. More workers than lines is fine.
- It returns the line with the largest milliseconds value among the lines that parse and whose path isn't ignored, or `None` if there are none. If several lines tie, the earliest in `lines` wins.
- The returned `&str` points into `lines`. Nothing in the log is copied.

```rust
let log = vec!["GET /export 200 9000".to_string(), "GET /orders 200 35".to_string()];
let cruncher = Cruncher::new();
assert_eq!(cruncher.slowest(&log, 2), Some("GET /export 200 9000"));
cruncher.ignore("/export");
assert_eq!(cruncher.slowest(&log, 2), Some("GET /orders 200 35"));
```

Two things you haven't met: a slice's `chunks(n)` lends out its contiguous pieces of `n` items, the last one shorter if they don't divide evenly, and panics if `n` is 0; and `div_ceil` is division that rounds up.

```rust
let readings = [3, 8, 1, 9, 4];
for piece in readings.chunks(2) {
    println!("{piece:?}");          // [3, 8], then [1, 9], then [4]
}
7_usize.div_ceil(2)                 // 4
```

Every test runs the cruncher on a thread of its own and waits up to two seconds: "still waiting after 2 seconds for a search for the slowest line: is a thread waiting for a lock that is never let go?" Some tests show the line `slowest` lent back by its place in the log, such as `Some(Ok(4))`; `Some(Err(...))`, with the line's text, means it was a copy.

On the way you may meet:

- Call centre's **E0521** "borrowed data escapes outside of method", with "`lines` is only valid in the method body" and "argument requires that `'a` must outlive `'static`".
- "lifetime may not live long enough", twice, if a helper method that takes `&self` and a piece of the log returns a line with no lifetime written. By elision rule 3 the line it returns borrows from `self`. At the helper it's "method was supposed to return data with lifetime `'2` but it is returning data with lifetime `'1`"; at `slowest`, "... with lifetime `'a` but it is returning data with lifetime `'1`", with the help to write `&'a self`. Don't take that one: it would tie the answer to the cruncher as well as to the log.
