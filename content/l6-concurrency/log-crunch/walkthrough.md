<!-- stage: core -->
`crunch_chunks` is Pizza ovens' `bake_all`: spawn every thread, collect the handles, then join them in order, which is the order of the reports. `thread::current().id()` goes inside the closure, or every report records the caller.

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

pub fn crunch_pool(chunks: Vec<Vec<String>>, workers: usize, started: fn()) -> Vec<ChunkReport> {
    let workers = workers.max(1).min(chunks.len());
    let next = AtomicUsize::new(0);
    let mut reports: Vec<Option<ChunkReport>> = vec![None; chunks.len()];

    thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut crunched = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::SeqCst);
                        let Some(chunk) = chunks.get(index) else {
                            break;
                        };
                        if crunched.is_empty() {
                            started(); // holding its first chunk
                        }
                        let report = ChunkReport {
                            stats: crunch_chunk(chunk),
                            thread: thread::current().id(),
                        };
                        crunched.push((index, report));
                    }
                    crunched
                })
            })
            .collect();
        for handle in handles {
            for (index, report) in handle.join().expect("a worker's thread panicked") {
                reports[index] = Some(report);
            }
        }
    });

    reports
        .into_iter()
        .map(|report| report.expect("every chunk is taken by exactly one worker"))
        .collect()
}
```

The pool puts three earlier lessons together. The workers borrow `chunks` and `next` inside `thread::scope`, Call centre's way, so nothing is cloned or wrapped in an `Arc`. `fetch_add` is the queue: Toll booth's one operation that hands every caller a different number, so no two workers get the same index, and one that gets an index past the end stops. The results go into nothing shared: each worker keeps its own `(index, report)` pairs and hands them back through its join handle, as Call centre's operators did their tallies, and only the caller writes into `reports`. Several scoped threads writing into one `Vec` is what E0499 refuses.

A `Mutex<VecDeque<(usize, Vec<String>)>>` works as the queue too, as long as the guard goes before the crunching. `while let Some(job) = queue.lock().unwrap().pop_front()` doesn't do that: a temporary in a `while let` condition lives until the end of the loop body, so each worker holds the lock while it crunches and the pool runs one chunk at a time. That's why `started` comes after the first take: the test's workers wait at a barrier holding their first chunk, and one still holding the queue's guard there keeps the other two from ever reaching it. `let job = queue.lock().unwrap().pop_front();` on a line of its own drops the guard at the semicolon. A channel of chunks with the `Receiver` in an `Arc<Mutex<_>>` works too, if the sender is dropped after the last chunk (Harbour's lesson); otherwise the workers wait for ever.

`load` then `fetch_add` can pass the tests and isn't right: in two steps, two workers can take the same chunk and skip the next; the tests catch that only when the timing lands. Splitting the chunks into fixed groups, one per worker, passes too and is a real pool, but a worker given the slow chunks finishes last while the others idle; a shared queue keeps them all busy.

<!-- stage: stretch1 -->
The API settles the tool, an `Arc<Mutex<_>>` the caller shares, and the dashboard rule settles how it's used:

```rust
pub fn tally_statuses(chunks: Vec<Vec<String>>, tally: Arc<Mutex<HashMap<u16, usize>>>) {
    let handles: Vec<_> = chunks
        .into_iter()
        .map(|chunk| {
            let tally = Arc::clone(&tally);
            thread::spawn(move || {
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

This is two earlier lessons in one closure. Call centre's: count where nobody else can see, in a map this thread owns, with no lock at all. Box office's: what must happen together happens under one guard. Every count from a chunk goes in under the same guard, so whenever the dashboard takes the lock, each chunk is either all in or not in yet.

Locking once per line, `*tally.lock().unwrap().entry(status).or_default() += 1`, is the first version most people write, and it passes every test: the totals come out the same. But between one line's guard and the next, the dashboard can lock the map and see a chunk half counted. And the workers queue for one lock thousands of times, so they mostly wait for each other. Counting privately and merging once fixes both: the rule, and the queueing. Keep critical sections short; do the work outside, and take the lock to publish.

The clone is made on the line before the `move` closure and shadows the name, so the closure takes the clone. Joining every handle is what the `strong_count` test checks: each worker's clone is dropped when its closure ends, and the join is how the caller knows that has happened.

Taking the tally's lock in `tally_statuses` itself and holding it while you join deadlocks whenever a worker is still running, which is nearly always; the tests time out on it, though not by a rule they can force.

Unwrapping the lock is right here, by Box office's rule: a worker that panicked part-way through adding its counts could have left the tally with half a chunk in it.

<!-- stage: stretch2 -->
`stream_errors` is Harbour's ships and quay, with the caller as the crane. `page_errors` builds on it:

```rust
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
                if tx.send(ErrorHit { chunk: index, entry }).is_err() {
                    return; // the receiver has gone; nobody wants the rest
                }
            }
        });
    }
    rx
}

pub fn page_errors(chunks: Vec<Vec<String>>) -> Receiver<ErrorHit> {
    let hits = stream_errors(chunks);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut paged = HashSet::new();
        for hit in hits {
            if paged.insert(hit.entry.path.clone()) && tx.send(hit).is_err() {
                return;
            }
        }
    });
    rx
}
```

In `stream_errors`, Harbour's `drop(tx)` isn't needed: the original `tx` is a local, dropped when the function returns `rx`, so the channel lives exactly as long as the workers. The handles are dropped without a join, which detaches the threads, and the channel is how the caller learns they're done.

The pager needs a memory of the paths paged so far, and the question is who owns it. Here one thread does: it reads every hit from `stream_errors`, and passes on only those whose path `insert` hasn't seen. Nothing is shared, so nothing is locked, and the workers don't wait for each other at all. When the workers finish, the inner channel closes, the forwarding loop ends, its `tx` is dropped, and the caller's channel closes behind the last page.

The other good answer shares a `Mutex<HashSet<String>>` between the workers, and each worker sends a hit only if `insert` under the lock returns `true`. What doesn't work is Box office's mistake: `contains` under one guard and `insert` under another lets two workers both see a path as new, and both page it. The test with eight chunks failing on one path catches that only when the timing lands; the rule holds on every run.

Joining the workers before returning `rx` passes too, since the channel has no limit, but nothing reaches the engineer until the whole log is searched.

Hits from one chunk stay in line order through both channels, because one thread sends them and one thread forwards them, so the first page for a path within a chunk is its first error there. Between chunks there's no order to keep, which is why the tests sort.

<!-- stage: stretch3 -->
Scoped threads let the workers borrow both the log and the cruncher, and an `RwLock` lets all of them read the ignore list at once:

```rust
pub struct Cruncher {
    ignored: RwLock<HashSet<String>>,
}

impl Cruncher {
    pub fn ignore(&self, path: &str) {
        self.ignored.write().expect("ignore list lock poisoned").insert(path.to_string());
    }

    pub fn is_ignored(&self, path: &str) -> bool {
        self.ignored.read().expect("ignore list lock poisoned").contains(path)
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
                .reduce(|best, candidate| if candidate.0 > best.0 { candidate } else { best })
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
            if !ignored.contains(&entry.path) && best.is_none_or(|(millis, _)| entry.millis > millis) {
                best = Some((entry.millis, line));
            }
        }
        best
    }
}
```

(`new` is `Self::default()`, with `#[derive(Default)]` on the struct. `is_none_or` is true for `None` or when the closure is; `reduce` is a `fold` that starts from the first item.)

`thread::scope` is Call centre's stretch 3; what's new is that the answer leaves the scope. It can, because it borrows from `lines`, which was alive before the scope began, not from anything a thread owns. The `'a` on the helper is what carries that through: written out, the line it returns borrows from the piece, which borrows from `lines`. Left out, it borrows from `self`, and `slowest` can't promise `'a`. `move` on the scoped closure copies two references, `chunk` and `self`.

`RwLock` is Box office's stretch 3 again: every worker holds a read guard at once, where a `Mutex` would make them take turns. A `Mutex` passes every test, since no test can see the workers queueing, and it breaks the rule that no worker waits to read.

`div_ceil` gives at most `workers` pieces, and the `.max(1)` is there because `chunks(0)` panics, which is what an empty log would ask for. Ties are broken twice, with a strict `>` in both places: inside a piece, and across pieces, joined in order. `max_by_key`, from Race results, returns the *last* of several equal maximums, so it gets the tie wrong.

Cloning each piece into `thread::spawn` and handing back an index to look up in `lines` also passes the tests, with a copy of the whole log made to get there, which is the one thing this stage says not to do.
