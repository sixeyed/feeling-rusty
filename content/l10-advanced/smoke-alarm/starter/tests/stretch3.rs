//! Stretch 3: a crash report from a panic hook.
//!
//! A process has one panic hook, shared by every thread, and the tests in a
//! file run on threads of one process. So every test here takes the same
//! lock before it touches the hook, and puts the hook back before it
//! asserts anything.

use std::backtrace::{Backtrace, BacktraceStatus};
use std::panic::{self, PanicHookInfo};
use std::sync::{Arc, Mutex, PoisonError};

use l10_smoke_alarm::{report_crashes, CrashLog};

static HOOK: Mutex<()> = Mutex::new(());

/// Runs `test` while holding the lock every test here takes, with a quiet
/// hook in place that records each panic's message, then puts the hook from
/// before back, whatever `test` did. Returns what `test` returned and what
/// the quiet hook recorded.
fn under_a_quiet_hook<R>(test: impl FnOnce() -> R) -> (R, Vec<String>) {
    let _turn = HOOK.lock().unwrap_or_else(PoisonError::into_inner);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let before = PutBack(Some(panic::take_hook()));
    let recorder = Arc::clone(&seen);
    panic::set_hook(Box::new(move |info| {
        let message = info.payload_as_str().unwrap_or("?").to_string();
        recorder
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(message);
    }));
    let result = test();
    drop(before);
    let seen = seen.lock().unwrap_or_else(PoisonError::into_inner).clone();
    (result, seen)
}

/// A panic hook, as `take_hook` hands it back.
type Hook = Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send + 'static>;

/// Puts a hook back when dropped, even if the test panicked on the way.
struct PutBack(Option<Hook>);

impl Drop for PutBack {
    fn drop(&mut self) {
        if let Some(hook) = self.0.take() {
            panic::set_hook(hook);
        }
    }
}

/// What the report should say about the backtrace. `Backtrace::capture`
/// reads the same environment variables wherever it's called, so the test
/// asks it too.
fn backtrace_status() -> &'static str {
    match Backtrace::capture().status() {
        BacktraceStatus::Captured => "captured",
        BacktraceStatus::Disabled => "disabled",
        BacktraceStatus::Unsupported => "unsupported",
        _ => "unknown",
    }
}

#[test]
fn a_crash_report_says_where_and_what() {
    let log = CrashLog::new();
    let ((line, outcome), _) = under_a_quiet_hook(|| {
        let line = line!() + 1;
        let outcome = report_crashes(&log, || panic!("the battery fell out"));
        (line, outcome)
    });
    assert!(
        outcome.is_err(),
        "the work panicked, so report_crashes should give an Err"
    );
    let expected = format!(
        "crashed at {}:{line}: the battery fell out (backtrace {})",
        file!(),
        backtrace_status()
    );
    assert_eq!(log.lines(), [expected]);
}

#[test]
fn a_formatted_message_is_reported_in_full() {
    let log = CrashLog::new();
    let (line, _) = under_a_quiet_hook(|| {
        let line = line!() + 1;
        let _ = report_crashes(&log, || panic!("reading {} arrived after reading {}", 7, 9));
        line
    });
    let expected = format!(
        "crashed at {}:{line}: reading 7 arrived after reading 9 (backtrace {})",
        file!(),
        backtrace_status()
    );
    assert_eq!(log.lines(), [expected]);
}

#[test]
fn a_panic_with_no_message_still_gets_a_report() {
    let log = CrashLog::new();
    let (line, _) = under_a_quiet_hook(|| {
        let line = line!() + 1;
        let _ = report_crashes(&log, || panic::panic_any(404_u16));
        line
    });
    let expected = format!(
        "crashed at {}:{line}: no message (backtrace {})",
        file!(),
        backtrace_status()
    );
    assert_eq!(log.lines(), [expected]);
}

#[test]
fn the_previous_hook_still_runs_and_is_put_back() {
    let log = CrashLog::new();
    let (_, seen) = under_a_quiet_hook(|| {
        let _ = report_crashes(&log, || panic!("smoke in the kitchen"));
        let _ = panic::catch_unwind(|| panic!("after the report"));
    });
    assert_eq!(
        log.lines().len(),
        1,
        "only the panic inside report_crashes should be in the log: {:?}",
        log.lines()
    );
    assert_eq!(
        seen,
        ["smoke in the kitchen", "after the report"],
        "the hook from before should see the first panic too, and be the hook again afterwards"
    );
}

#[test]
fn work_that_does_not_panic_hands_back_its_answer() {
    let log = CrashLog::new();
    let (outcome, seen) = under_a_quiet_hook(|| report_crashes(&log, || 6 * 7));
    assert_eq!(outcome.ok(), Some(42));
    assert!(
        log.lines().is_empty(),
        "nothing panicked: {:?}",
        log.lines()
    );
    assert!(seen.is_empty());
}
