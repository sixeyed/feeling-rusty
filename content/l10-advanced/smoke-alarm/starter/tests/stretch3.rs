//! Stretch 3: a crash report from a panic hook.
//!
//! A process has one panic hook, shared by every thread, and the tests in a
//! file run on threads of one process. So every test here holds the same
//! lock from its first line to its last, and puts the hook back before it
//! asserts anything.

use std::backtrace::{Backtrace, BacktraceStatus};
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use l10_smoke_alarm::{crash_line, report_crashes, CrashLog};

static HOOK: Mutex<()> = Mutex::new(());

/// Takes the lock every test here holds for its whole run.
fn my_turn() -> MutexGuard<'static, ()> {
    HOOK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A panic hook, as `take_hook` hands it back.
type Hook = Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send + 'static>;

/// The message of a caught panic, for a failure message of the test's own.
fn message_of(payload: &(dyn std::any::Any + Send)) -> &str {
    payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("a value that isn't a string")
}

/// Runs `test` with a quiet hook in place that records each panic's
/// message, then puts the hook from before back, whatever `test` did, and
/// returns what `test` returned and what the quiet hook recorded. If `test`
/// itself panics, the hook is put back first and then the test fails.
fn under_a_quiet_hook<R>(test: impl FnOnce() -> R) -> (R, Vec<String>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let before: Hook = panic::take_hook();
    let recorder = Arc::clone(&seen);
    panic::set_hook(Box::new(move |info| {
        let message = info.payload_as_str().unwrap_or("?").to_string();
        recorder
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(message);
    }));
    // `set_hook` panics on a thread that is already panicking, so a panic
    // from `test` is caught, and only passed on once the hook is back.
    let result = panic::catch_unwind(AssertUnwindSafe(test));
    panic::set_hook(before);
    let result = result.unwrap_or_else(|payload| {
        panic!(
            "report_crashes panicked instead of returning: {}",
            message_of(payload.as_ref())
        )
    });
    let seen = seen.lock().unwrap_or_else(PoisonError::into_inner).clone();
    (result, seen)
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
    let _turn = my_turn();
    let log = CrashLog::new();
    let ((line, outcome), _) = under_a_quiet_hook(|| {
        let line = line!() + 3;
        let outcome = report_crashes(&log, || {
            let part = "battery";
            panic!("the {part} fell out")
        });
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
    let _turn = my_turn();
    let log = CrashLog::new();
    let (line, _) = under_a_quiet_hook(|| {
        let line = line!() + 3;
        let _ = report_crashes(&log, || {
            let (late, last) = (7, 9);
            panic!("reading {late} arrived after reading {last}")
        });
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
    let _turn = my_turn();
    let log = CrashLog::new();
    let (line, _) = under_a_quiet_hook(|| {
        let line = line!() + 3;
        let _ = report_crashes(&log, || {
            let code = 404_u16;
            panic::panic_any(code)
        });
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
fn crash_line_reads_the_panic_its_hook_is_given() {
    let _turn = my_turn();
    let lines = Arc::new(Mutex::new(Vec::new()));
    let before: Hook = panic::take_hook();
    let writer = Arc::clone(&lines);
    panic::set_hook(Box::new(move |info| {
        let line = crash_line(info);
        writer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(line);
    }));
    let line = line!() + 1;
    let _ = panic::catch_unwind(|| panic!("the hush button stuck"));
    panic::set_hook(before);
    let expected = format!(
        "crashed at {}:{line}: the hush button stuck (backtrace {})",
        file!(),
        backtrace_status()
    );
    let lines = lines.lock().unwrap_or_else(PoisonError::into_inner).clone();
    assert_eq!(lines, [expected]);
}

#[test]
fn the_previous_hook_still_runs_and_is_put_back() {
    let _turn = my_turn();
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
    let _turn = my_turn();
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
