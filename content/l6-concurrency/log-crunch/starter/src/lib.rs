//! Log crunch: summarise web server log lines on several threads.
//!
//! A log line looks like `GET /orders 200 35`: method, path, status code and
//! the time taken in milliseconds, separated by single spaces.
//!
//! `Entry`, `Stats` and `crunch_chunk` are finished and single-threaded.
//! Your work starts at `crunch_chunks`.

use std::thread::ThreadId;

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
    todo!(
        "spawn a thread per chunk, then join them in order: {}",
        chunks.len()
    )
}

/// Adds up the stats from every report.
pub fn total(reports: &[ChunkReport]) -> Stats {
    todo!("merge the stats of {} reports", reports.len())
}

/// Crunches the chunks on a pool of at most `workers` threads.
///
/// The reports come back in chunk order, each with the id of the worker that
/// crunched it.
pub fn crunch_pool(chunks: Vec<Vec<String>>, workers: usize, started: fn()) -> Vec<ChunkReport> {
    let _ = started;
    todo!(
        "share {} chunks out between at most {workers} workers",
        chunks.len()
    )
}
