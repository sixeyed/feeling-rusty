use std::backtrace::{Backtrace, BacktraceStatus};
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

/// A panic hook, as `take_hook` hands it back, shared so that two closures
/// can hold it.
type Hook = Arc<dyn Fn(&PanicHookInfo<'_>) + Send + Sync + 'static>;

/// The one-line crash report for a panic: where it happened, what it said,
/// and whether a backtrace could be taken.
pub fn crash_line(info: &PanicHookInfo<'_>) -> String {
    let place = match info.location() {
        Some(location) => format!("{}:{}", location.file(), location.line()),
        None => String::from("an unknown place"),
    };
    let message = info.payload_as_str().unwrap_or("no message");
    let backtrace = match Backtrace::capture().status() {
        BacktraceStatus::Captured => "captured",
        BacktraceStatus::Disabled => "disabled",
        BacktraceStatus::Unsupported => "unsupported",
        _ => "unknown",
    };
    format!("crashed at {place}: {message} (backtrace {backtrace})")
}

/// Runs `work`, writing a crash report to `log` if it panics. The hook that
/// was in place before still runs for the panic, and is put back afterwards.
pub fn report_crashes<R>(
    log: &CrashLog,
    work: impl FnOnce() -> R + UnwindSafe,
) -> thread::Result<R> {
    let previous: Hook = Arc::from(panic::take_hook());

    let log = log.clone();
    let also = Arc::clone(&previous);
    panic::set_hook(Box::new(move |info| {
        log.write(crash_line(info));
        also(info);
    }));

    let outcome = panic::catch_unwind(work);

    // Dropping our hook drops its handle on `previous`, and the log's.
    drop(panic::take_hook());
    panic::set_hook(Box::new(move |info| previous(info)));
    outcome
}
