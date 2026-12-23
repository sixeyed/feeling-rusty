//! Stretch 1: from a crash to a fix.
//!
//! One test here swaps the panic hook, to count panics that the parser
//! might catch itself. A process has one panic hook, shared by every
//! thread, and the tests in a file run on threads of one process, so every
//! test here holds the same lock from its first line to its last, and the
//! hook is put back before anything is asserted.

mod common;

use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use common::{scanner_inputs, SCAN, SEED};
use l10_parcel_scanner::{first_crash, fuzz_one, parse_label, LabelError};

static HOOK: Mutex<()> = Mutex::new(());

/// Takes the lock every test here holds for its whole run.
fn my_turn() -> MutexGuard<'static, ()> {
    HOOK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A scan of `count` inputs from `seed` through `parse_label`.
fn scan(seed: u64, count: usize) -> Option<String> {
    first_crash(scanner_inputs(seed, count), |data| {
        fuzz_one(data, |text| {
            let _ = parse_label(text);
        })
    })
    .map(|input| String::from_utf8_lossy(&input).into_owned())
}

/// A whole label, with `tracking` and `name` filled in.
fn label_with(tracking: &str, name: &str) -> String {
    format!(
        "tracking: {tracking}\nname: {name}\nstreet: 12 Mill Lane\ntown: Hebden Bridge\npostcode: HX7 8AB\nweight: 1.250kg\n"
    )
}

#[test]
fn the_scan_finds_no_crash_in_parse_label() {
    let _turn = my_turn();
    if let Some(input) = scan(SEED, SCAN) {
        panic!("parse_label still panics on this input from the scan; shrink it, then fix the parser:\n{input:?}");
    }
}

#[test]
fn scans_with_twenty_other_seeds_find_no_crash_either() {
    let _turn = my_turn();
    for seed in 100..120 {
        if let Some(input) = scan(seed, SCAN) {
            panic!("with seed {seed}, parse_label panics on:\n{input:?}");
        }
    }
}

#[test]
fn parse_label_never_panics_not_even_where_it_catches_the_panic_itself() {
    let _turn = my_turn();
    let panics = Arc::new(AtomicUsize::new(0));
    let first = Arc::new(Mutex::new(None));
    let before = panic::take_hook();
    let counter = Arc::clone(&panics);
    let recorder = Arc::clone(&first);
    panic::set_hook(Box::new(move |info| {
        counter.fetch_add(1, Ordering::SeqCst);
        let mut first = recorder.lock().unwrap_or_else(PoisonError::into_inner);
        if first.is_none() {
            let place = info
                .location()
                .map(|at| format!("{}:{}", at.file(), at.line()))
                .unwrap_or_default();
            let message = info.payload_as_str().unwrap_or("no message");
            *first = Some(format!("at {place}: {message}"));
        }
    }));
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
        for data in scanner_inputs(SEED, SCAN) {
            if let Ok(text) = std::str::from_utf8(&data) {
                let _ = parse_label(text);
            }
        }
    }));
    panic::set_hook(before);
    let first = first
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
        .unwrap_or_default();
    assert!(
        outcome.is_ok(),
        "parse_label panicked during the scan, {first}"
    );
    assert_eq!(
        panics.load(Ordering::SeqCst),
        0,
        "parse_label should refuse a bad label without panicking at all, and catching its own panic still counts: the first panic was {first}"
    );
}

#[test]
fn odd_labels_are_refused_not_read() {
    let _turn = my_turn();
    for tracking in ["Cé48213", "ÉÉ482130", "CR48213€"] {
        let text = label_with(tracking, "Ada Lovelace");
        assert_eq!(
            parse_label(&text),
            Err(LabelError::BadTracking),
            "the label {text:?}"
        );
    }
}

#[test]
fn good_labels_still_read_and_bad_ones_are_still_refused() {
    let _turn = my_turn();
    let text = label_with("CR482130", "Zoë Brontë");
    let label = parse_label(&text).expect("a good label");
    assert_eq!(label.tracking, "CR482130");
    assert_eq!(label.name, "Zoë Brontë");
    assert_eq!(label.weight_grams, 1250);
    for tracking in [
        "cr482130",
        "CR48213",
        "CR4821300",
        "C1482130",
        "CRX82130",
        "",
    ] {
        let text = label_with(tracking, "Ada Lovelace");
        assert_eq!(
            parse_label(&text),
            Err(LabelError::BadTracking),
            "the label {text:?}"
        );
    }
}
