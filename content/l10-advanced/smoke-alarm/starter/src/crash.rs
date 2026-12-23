use std::panic::{self, PanicHookInfo, UnwindSafe};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

/// Where crash reports go: a list of lines, shared by every clone.
#[derive(Debug, Clone, Default)]
pub struct CrashLog {
    lines: Arc<Mutex<Vec<String>>>,
}

impl CrashLog {
    /// An empty log.
    pub fn new() -> CrashLog {
        CrashLog::default()
    }

    /// Adds a line. This never panics, so a panic hook can call it.
    pub fn write(&self, line: String) {
        self.lines
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(line);
    }

    /// Every line written so far, oldest first.
    pub fn lines(&self) -> Vec<String> {
        self.lines
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// The one-line crash report for a panic. Not written yet.
pub fn crash_line(info: &PanicHookInfo<'_>) -> String {
    // A placeholder that can't panic. This runs inside a panic hook, and a
    // panic there aborts the whole program, so it isn't a `todo!()`.
    let _ = info;
    String::from("no crash report yet")
}

/// Runs `work`, writing a crash report to `log` if it panics. Not written
/// yet: for now it runs `work` and reports nothing.
pub fn report_crashes<R>(
    log: &CrashLog,
    work: impl FnOnce() -> R + UnwindSafe,
) -> thread::Result<R> {
    let _ = log;
    panic::catch_unwind(work)
}
