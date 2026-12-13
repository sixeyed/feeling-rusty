//! Catches what the sorter logs, one test at a time.
//!
//! `log` has one logger for the whole test program, and the tests in a file
//! run side by side on threads of that program. So the logger here is
//! installed once, lets every level through `log`'s own check, and keeps a
//! line only for the thread that logged it, and only if a test on that
//! thread is catching lines at that level. Each test sees its own lines and
//! nobody else's.

#![allow(dead_code)]

use l7_parcel_sorter::{Parcel, Sorter};
use log::{Level, LevelFilter, Log, Metadata, Record};
use std::cell::RefCell;
use std::sync::Once;

/// One line the sorter logged.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub level: Level,
    pub target: String,
    pub message: String,
}

/// What one thread is catching: the most detailed level it keeps, and
/// the lines so far.
struct Catching {
    keep: LevelFilter,
    lines: Vec<Line>,
}

thread_local! {
    static CATCHING: RefCell<Option<Catching>> = const { RefCell::new(None) };
}

struct PerThreadLogger;

impl Log for PerThreadLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        CATCHING
            .try_with(|catching| {
                catching
                    .borrow()
                    .as_ref()
                    .is_some_and(|catching| metadata.level() <= catching.keep)
            })
            .unwrap_or(false)
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let line = Line {
            level: record.level(),
            target: record.target().to_string(),
            message: record.args().to_string(),
        };
        let _ = CATCHING.try_with(|catching| {
            if let Some(catching) = catching.borrow_mut().as_mut() {
                catching.lines.push(line);
            }
        });
    }

    fn flush(&self) {}
}

static LOGGER: PerThreadLogger = PerThreadLogger;
static INSTALL: Once = Once::new();

/// Stops this thread catching lines, even if the work panicked.
struct StopCatching;

impl Drop for StopCatching {
    fn drop(&mut self) {
        let _ = CATCHING.try_with(|catching| catching.borrow_mut().take());
    }
}

/// Runs `work`, and returns what it returned with every line logged on
/// this thread while it ran, at `keep` or more serious.
pub fn capture_log<T>(keep: LevelFilter, work: impl FnOnce() -> T) -> (T, Vec<Line>) {
    INSTALL.call_once(|| {
        log::set_logger(&LOGGER).expect("another logger was installed first");
        log::set_max_level(LevelFilter::Trace);
    });
    CATCHING.with(|catching| {
        *catching.borrow_mut() = Some(Catching {
            keep,
            lines: Vec::new(),
        })
    });
    let _stop = StopCatching;
    let result = work();
    let lines = CATCHING
        .with(|catching| catching.borrow_mut().take())
        .map(|catching| catching.lines)
        .unwrap_or_default();
    (result, lines)
}

/// The depot's routes, as every test uses them.
pub fn depot() -> Sorter {
    Sorter::new(&[("LS", "A3"), ("BD", "A4"), ("HG", "C1"), ("YO", "C2")])
}

/// A parcel with a made-up address.
pub fn parcel(id: &str, postcode: &str, weight_grams: u32) -> Parcel {
    Parcel::new(
        id,
        postcode,
        weight_grams,
        &format!("{} Example Street, Testington", &id[1..]),
    )
}

/// The lines at `level` whose message mentions `id`.
pub fn lines_about<'a>(lines: &'a [Line], level: Level, id: &str) -> Vec<&'a Line> {
    lines
        .iter()
        .filter(|line| line.level == level && line.message.contains(id))
        .collect()
}

/// Every line that mentions `id`, one to a line, for a failure message.
pub fn everything_about(lines: &[Line], id: &str) -> String {
    let about: Vec<String> = lines
        .iter()
        .filter(|line| line.message.contains(id))
        .map(|line| format!("    {} {}", line.level, line.message))
        .collect();
    if about.is_empty() {
        "    (nothing)".to_string()
    } else {
        about.join("\n")
    }
}

/// The bay a parcel is in, if any.
pub fn bay_of(bays: &std::collections::BTreeMap<String, Vec<String>>, id: &str) -> Option<String> {
    bays.iter()
        .find(|(_, ids)| ids.iter().any(|each| each == id))
        .map(|(bay, _)| bay.clone())
}
