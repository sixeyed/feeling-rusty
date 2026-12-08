//! Log crunch: summarise web server log lines on several threads.
//!
//! A log line looks like `GET /orders 200 35`: method, path, status code and
//! the time taken in milliseconds, separated by single spaces.
//!
//! `Entry`, `Stats` and `crunch_chunk` are single-threaded building blocks;
//! everything after them fans the work out across threads.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, RwLock};
use std::thread::{self, ThreadId};

/// One parsed log line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub method: String,
    pub path: String,
    pub status: u16,
    pub millis: u64,
}

impl Entry {
    /// Parses a line such as `GET /orders 200 35`.
    ///
    /// Returns `None` when the line does not have exactly four fields or a
    /// number does not parse.
    pub fn parse(line: &str) -> Option<Entry> {
        let mut parts = line.split(' ');
        let method = parts.next()?;
        let path = parts.next()?;
        let status = parts.next()?.parse().ok()?;
        let millis = parts.next()?.parse().ok()?;
        if method.is_empty() || parts.next().is_some() {
            return None;
        }
        Some(Entry {
            method: method.to_string(),
            path: path.to_string(),
            status,
            millis,
        })
    }

    /// A server error is any status of 500 or above.
    pub fn is_error(&self) -> bool {
        self.status >= 500
    }
}

/// Totals for a batch of log lines.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    /// Lines that parsed.
    pub requests: usize,
    /// Parsed lines with a status of 500 or above.
    pub errors: usize,
    /// Sum of the time taken by every parsed line.
    pub total_ms: u64,
    /// Lines that did not parse.
    pub skipped: usize,
}

impl Stats {
    /// Counts one raw line.
    pub fn add_line(&mut self, line: &str) {
        match Entry::parse(line) {
            Some(entry) => {
                self.requests += 1;
                self.total_ms += entry.millis;
                if entry.is_error() {
                    self.errors += 1;
                }
            }
            None => self.skipped += 1,
        }
    }

    /// Combines two sets of totals.
    pub fn merge(self, other: Stats) -> Stats {
        Stats {
            requests: self.requests + other.requests,
            errors: self.errors + other.errors,
            total_ms: self.total_ms + other.total_ms,
            skipped: self.skipped + other.skipped,
        }
    }
}

/// Summarises one chunk of lines on the current thread.
pub fn crunch_chunk(lines: &[String]) -> Stats {
    let mut stats = Stats::default();
    for line in lines {
        stats.add_line(line);
    }
    stats
}

/// What one worker thread found, and which thread it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkReport {
    pub stats: Stats,
    pub thread: ThreadId,
}

/// Summarises every chunk on its own thread.
///
/// The reports come back in the same order as the chunks.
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

/// Adds up the stats from every report.
pub fn total(reports: &[ChunkReport]) -> Stats {
    reports
        .iter()
        .fold(Stats::default(), |sum, report| sum.merge(report.stats))
}

/// Crunches the chunks on a pool of at most `workers` threads (`0` counts as
/// `1`, and there are never more workers than chunks).
///
/// Each worker calls `started` once, on its own thread, after it has taken
/// its first chunk and before it crunches it. The reports come back in chunk
/// order, each with the id of the worker that crunched it.
pub fn crunch_pool(chunks: Vec<Vec<String>>, workers: usize, started: fn()) -> Vec<ChunkReport> {
    let workers = workers.max(1).min(chunks.len());
    // The index of the next chunk nobody has taken yet.
    let next = AtomicUsize::new(0);
    let mut reports: Vec<Option<ChunkReport>> = vec![None; chunks.len()];

    thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut crunched = Vec::new();
                    loop {
                        // Taking a chunk is one operation, so no two workers
                        // can be handed the same one.
                        let index = next.fetch_add(1, Ordering::SeqCst);
                        let Some(chunk) = chunks.get(index) else {
                            break;
                        };
                        if crunched.is_empty() {
                            // This worker's first chunk: it is running.
                            started();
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

/// Counts status codes from every chunk into a tally the caller also holds.
///
/// Each chunk is counted on its own thread. Counts are added to whatever is
/// already in the tally, and every worker has finished by the time this
/// returns.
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

/// A server error found by a worker, tagged with the chunk it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorHit {
    pub chunk: usize,
    pub entry: Entry,
}

/// Starts a worker per chunk and streams back every server error they find.
///
/// Returns straight away. The receiver yields hits as workers find them and
/// closes once every worker has finished.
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

/// Pages the on-call engineer once for each path that has a server error:
/// the first hit on that path to arrive, and nothing more about it.
///
/// Returns straight away. The receiver closes once every chunk has been
/// searched.
pub fn page_errors(chunks: Vec<Vec<String>>) -> Receiver<ErrorHit> {
    let hits = stream_errors(chunks);
    let (tx, rx) = mpsc::channel();
    // One thread owns the set of paths already paged, so nothing is shared.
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

/// Finds slow requests in a borrowed log, skipping paths it has been told to
/// ignore.
#[derive(Debug, Default)]
pub struct Cruncher {
    ignored: RwLock<HashSet<String>>,
}

impl Cruncher {
    /// Creates a cruncher that ignores nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// Leaves `path` out of future searches.
    pub fn ignore(&self, path: &str) {
        self.ignored
            .write()
            .expect("ignore list lock poisoned")
            .insert(path.to_string());
    }

    /// Whether `path` is currently being ignored.
    pub fn is_ignored(&self, path: &str) -> bool {
        self.ignored
            .read()
            .expect("ignore list lock poisoned")
            .contains(path)
    }

    /// Returns the line with the largest time taken, searching on up to
    /// `workers` threads (`0` is treated as `1`).
    ///
    /// The result borrows from `lines`. When several lines tie, the earliest
    /// one wins.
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

    /// The slowest line in one chunk that isn't ignored, with its time.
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
