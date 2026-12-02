Last night's access log is too big to chew through on one core. The lines have already been split into chunks; your job is to crunch the chunks on separate threads and bring the answers back together. Each line looks like `GET /orders 200 35` (method, path, status, milliseconds), and the starter already has `Entry::parse`, `Stats` and a single-threaded `crunch_chunk` for you to build on.

<!-- stage: core -->
Give every chunk its own thread and collect what each one found.

```rust
pub fn crunch_chunks(chunks: Vec<Vec<String>>) -> Vec<ChunkReport>
pub fn total(reports: &[ChunkReport]) -> Stats
```

`ChunkReport` is in the starter: `{ stats: Stats, thread: ThreadId }`.

- `crunch_chunks` spawns one thread per chunk with `std::thread::spawn`. Each thread runs `crunch_chunk` on its chunk and records its own `thread::current().id()` in the report.
- Reports come back in the same order as the chunks, whichever thread finishes first.
- No chunks means no threads and an empty `Vec`.
- `total` merges the stats from every report (`Stats::merge` is there to help).

```rust
let reports = crunch_chunks(vec![
    vec!["GET /orders 200 35".to_string(), "GET /orders 500 900".to_string()],
    vec!["nonsense".to_string()],
]);
assert_eq!(reports[0].stats.requests, 2);
assert_eq!(reports[1].stats.skipped, 1);
assert_ne!(reports[0].thread, reports[1].thread);
assert_eq!(total(&reports).total_ms, 935);
```

<!-- stage: stretch1 -->
Ops keep a running count of status codes for the whole day, and they want this log added to it. The tally is shared: the caller holds on to it, and every worker thread updates the same map.

```rust
pub fn tally_statuses(chunks: Vec<Vec<String>>, tally: Arc<Mutex<HashMap<u16, usize>>>)
```

- One thread per chunk again. Each worker adds one to the count for the status of every line that parses; lines that don't parse are left out.
- Counts already in the tally stay, and yours are added on top.
- Don't return until every worker has finished. By then the workers' clones of the `Arc` should all be gone, so the caller's is the only one left.

```rust
let tally = Arc::new(Mutex::new(HashMap::from([(200, 100)])));
tally_statuses(vec![vec!["GET / 200 1".to_string()]], Arc::clone(&tally));
assert_eq!(tally.lock().unwrap()[&200], 101);
```

<!-- stage: stretch2 -->
The on-call engineer doesn't want to wait for the totals. They want server errors (status 500 and up, `Entry::is_error`) the moment a worker finds one. Send them down a channel.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorHit {
    pub chunk: usize,   // index of the chunk the line came from
    pub entry: Entry,
}

pub fn stream_errors(chunks: Vec<Vec<String>>) -> Receiver<ErrorHit>
```

`Receiver` is `std::sync::mpsc::Receiver`.

- Spawn one worker per chunk and return the receiver straight away, without joining the workers.
- Each worker sends an `ErrorHit` for every server error in its chunk, in line order. Hits from different chunks may interleave however they like.
- The channel must close once every worker has finished, so that `for hit in rx` ends. It must close when there are no errors at all, and when there are no chunks.

```rust
let rx = stream_errors(vec![
    vec!["GET /a 200 1".to_string()],
    vec!["GET /b 503 9".to_string()],
]);
let hits: Vec<ErrorHit> = rx.iter().collect();   // ends by itself
assert_eq!(hits.len(), 1);
assert_eq!(hits[0].chunk, 1);
assert_eq!(hits[0].entry.path, "/b");
```

<!-- stage: stretch3 -->
So far every worker has owned its chunk, which meant the caller had to give the lines away. Now the log stays where it is: find the slowest request in a *borrowed* slice and hand back a reference to the caller's own line. `thread::spawn` can't do that; `thread::scope` can.

Some paths are slow on purpose (exports, reports), so the cruncher keeps a list of paths to ignore. It is read constantly and changed rarely, which is what `RwLock` is for.

```rust
pub struct Cruncher { /* an RwLock<HashSet<String>> of ignored paths */ }

impl Cruncher {
    pub fn new() -> Self
    pub fn ignore(&self, path: &str)
    pub fn is_ignored(&self, path: &str) -> bool
    pub fn slowest<'a>(&self, lines: &'a [String], workers: usize) -> Option<&'a str>
}
```

- `ignore` takes `&self`, not `&mut self`: the lock provides the mutability.
- `slowest` splits `lines` into at most `workers` contiguous pieces and searches each on a scoped thread. Treat `workers == 0` as `1`. More workers than lines is fine.
- It returns the line with the largest milliseconds value among lines that parse and whose path isn't ignored, or `None` if there are none. If several lines tie, the earliest one in `lines` wins.
- The returned `&str` must point into `lines`. No cloning the log.

```rust
let log = vec!["GET /export 200 9000".to_string(), "GET /orders 200 35".to_string()];
let cruncher = Cruncher::new();
assert_eq!(cruncher.slowest(&log, 2), Some("GET /export 200 9000"));
cruncher.ignore("/export");
assert_eq!(cruncher.slowest(&log, 2), Some("GET /orders 200 35"));
```
