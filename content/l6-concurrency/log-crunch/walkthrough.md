<!-- stage: core -->
`thread::spawn` hands a closure to a new OS thread and returns immediately with a `JoinHandle`. The new thread might outlive the function that started it, so the closure can't borrow locals: it has to own what it uses. That is what `move` does here. Each chunk is moved into its thread, and nothing is shared.

The return value of the closure travels back through the handle. `join()` blocks until the thread has finished and returns `Result<T, Box<dyn Any + Send>>`; the `Err` case means the thread panicked. A panic in a worker is a bug in this program, so `expect` is a fair way to pass it on.

```rust
pub fn crunch_chunks(chunks: Vec<Vec<String>>) -> Vec<ChunkReport> {
    let handles: Vec<_> = chunks
        .into_iter()
        .map(|chunk| {
            thread::spawn(move || ChunkReport {
                stats: crunch_chunk(&chunk),
                thread: thread::current().id(),
            })
        })
        .collect();

    handles
        .into_iter()
        .map(|handle| handle.join().expect("worker thread panicked"))
        .collect()
}

pub fn total(reports: &[ChunkReport]) -> Stats {
    reports
        .iter()
        .fold(Stats::default(), |sum, report| sum.merge(report.stats))
}
```

The first `collect()` matters more than it looks. Iterators are lazy, so if you chain `.map(spawn).map(join)` in one pipeline, each thread is spawned and then joined before the next one starts. You get the right numbers, one thread at a time, and no speed-up. Collecting the handles forces every thread to start before the first join.

Joining in order is also what keeps the reports in chunk order. It doesn't matter that chunk 2's thread may finish first: its result waits in its handle until you ask for it.

Note where `thread::current().id()` is called: inside the closure. Call it outside and you record the caller's thread for every report.

<!-- stage: stretch1 -->
Now the threads really do share something. Two problems need solving and `Arc<Mutex<T>>` has one part for each. `Arc` answers "who owns it?": everyone holding a clone, and the value is freed when the last clone goes. `Mutex` answers "who may change it?": whoever holds the lock guard, one at a time.

```rust
pub fn tally_statuses(chunks: Vec<Vec<String>>, tally: Arc<Mutex<HashMap<u16, usize>>>) {
    let handles: Vec<_> = chunks
        .into_iter()
        .map(|chunk| {
            let tally = Arc::clone(&tally);
            thread::spawn(move || {
                // Count privately, then take the lock once to merge.
                let mut local: HashMap<u16, usize> = HashMap::new();
                for entry in chunk.iter().filter_map(|line| Entry::parse(line)) {
                    *local.entry(entry.status).or_default() += 1;
                }
                let mut shared = tally.lock().expect("tally mutex poisoned");
                for (status, count) in local {
                    *shared.entry(status).or_default() += count;
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().expect("worker thread panicked");
    }
}
```

The clone is made on the line *before* the `move` closure and shadows the name, so the closure captures the clone. If you write `Arc::clone(&tally)` inside the closure instead, the closure captures the original `tally`, the first iteration moves it, and the compiler stops you on the second.

Locking once per line (`*tally.lock().unwrap().entry(status).or_default() += 1`) is correct too, and it's the obvious first version. But then sixteen threads spend their time queueing for one lock, and the work is effectively serial again. Counting into a private map and merging once per chunk holds the lock for a few microseconds per thread. Keep critical sections short: do the work outside, take the lock to publish.

`lock()` returns a `Result` because a thread that panics while holding the guard "poisons" the mutex. Unwrapping is the usual response.

Joining is what makes the last test pass: each thread owns a clone of the `Arc`, and the clone is dropped when the thread's closure ends.

<!-- stage: stretch2 -->
Shared state is one way to get results out of threads; passing messages is the other. An `mpsc` channel is "multiple producer, single consumer": clone the `Sender` as often as you like, keep one `Receiver`.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorHit {
    pub chunk: usize,
    pub entry: Entry,
}

pub fn stream_errors(chunks: Vec<Vec<String>>) -> Receiver<ErrorHit> {
    let (tx, rx) = mpsc::channel();
    for (index, chunk) in chunks.into_iter().enumerate() {
        let tx = tx.clone();
        thread::spawn(move || {
            let errors = chunk
                .iter()
                .filter_map(|line| Entry::parse(line))
                .filter(Entry::is_error);
            for entry in errors {
                if tx
                    .send(ErrorHit {
                        chunk: index,
                        entry,
                    })
                    .is_err()
                {
                    // The receiver has gone away; nobody wants the rest.
                    return;
                }
            }
        });
    }
    // `tx` is dropped here, so only the workers' clones keep the channel open.
    rx
}
```

The whole exercise turns on one rule: the receiver sees "closed" when every sender has been dropped. Each worker's clone is dropped when its closure ends. The original `tx` is a local, so it is dropped when the function returns. After that, the channel's lifetime is exactly the lifetime of the workers.

The classic way to get this wrong is to keep a sender alive by accident: stash `tx` in a struct, or return it alongside `rx`, or move the original into the last worker in a way that leaves another copy around. The consumer's loop then never ends, which is why the tests give up after five seconds rather than hanging.

There are no handles to join. Dropping a `JoinHandle` detaches the thread; it carries on and the channel tells the caller when it's done. That is what lets the function return before the work is finished.

`send` fails only if the receiver has been dropped. Stopping early in that case is polite: there is no point parsing the rest of a chunk for nobody. `.unwrap()` there would turn "the caller lost interest" into a panic.

Order within a chunk comes for free, because one thread sends its hits in sequence. Order between chunks is up to the scheduler, so the tests sort or filter by chunk before comparing.

<!-- stage: stretch3 -->
`thread::spawn` demands `'static` closures because nothing ties the thread's life to the caller's stack frame. `thread::scope` supplies the missing guarantee: every thread spawned on the scope is joined before `scope` returns. With that, the compiler lets the threads borrow anything that outlives the scope, here both `lines` and `self`.

```rust
#[derive(Debug, Default)]
pub struct Cruncher {
    ignored: RwLock<HashSet<String>>,
}

impl Cruncher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ignore(&self, path: &str) {
        self.ignored
            .write()
            .expect("ignore list lock poisoned")
            .insert(path.to_string());
    }

    pub fn is_ignored(&self, path: &str) -> bool {
        self.ignored
            .read()
            .expect("ignore list lock poisoned")
            .contains(path)
    }

    pub fn slowest<'a>(&self, lines: &'a [String], workers: usize) -> Option<&'a str> {
        let chunk_size = lines.len().div_ceil(workers.max(1)).max(1);

        thread::scope(|scope| {
            let handles: Vec<_> = lines
                .chunks(chunk_size)
                .map(|chunk| scope.spawn(move || self.slowest_in(chunk)))
                .collect();

            handles
                .into_iter()
                .filter_map(|handle| handle.join().expect("worker thread panicked"))
                // Chunks are joined in order, so only a strictly slower line
                // may replace an earlier one.
                .reduce(|best, candidate| {
                    if candidate.0 > best.0 {
                        candidate
                    } else {
                        best
                    }
                })
                .map(|(_, line)| line)
        })
    }

    fn slowest_in<'a>(&self, chunk: &'a [String]) -> Option<(u64, &'a str)> {
        let ignored = self.ignored.read().expect("ignore list lock poisoned");
        let mut best: Option<(u64, &str)> = None;
        for line in chunk {
            let Some(entry) = Entry::parse(line) else {
                continue;
            };
            if ignored.contains(&entry.path) {
                continue;
            }
            if best.is_none_or(|(millis, _)| entry.millis > millis) {
                best = Some((entry.millis, line));
            }
        }
        best
    }
}
```

The `'a` on `slowest` says the result lives as long as the caller's slice, not as long as `self` or the scope. Giving the helper its own `'a` carries that through the thread boundary. `move` on the scoped closure only moves the `chunk` reference and the `&self`, both of which are `Copy`.

`RwLock` allows any number of readers or one writer. Every worker takes a read guard at once and none of them waits for another, where a `Mutex` would make them queue. `ignore` takes `&self` because the lock supplies interior mutability, and that is also why `Cruncher` is `Sync` and the last test can call it from two threads.

The tie rule is easy to break twice: use `>`, not `>=`, both inside a chunk and when reducing across chunks. `Iterator::max_by_key` looks tempting but returns the *last* maximum.

`div_ceil` gives at most `workers` pieces; the final `.max(1)` is there because `chunks(0)` panics, which is what you'd get for an empty log.
