//! Core: a fuzz target, and a loop that runs it until something panics.

mod common;

use std::cell::{Cell, RefCell};
use std::panic::{self, AssertUnwindSafe};

use common::{scanner_inputs, SCAN, SEED};
use l10_parcel_scanner::{first_crash, fuzz_one, parse_label};

#[test]
fn the_target_hands_text_to_the_parser_unchanged() {
    let seen = RefCell::new(Vec::new());
    for text in ["name: Zoë Brontë\n", "", "  weight:  1.250kg  "] {
        fuzz_one(text.as_bytes(), |given| {
            seen.borrow_mut().push(given.to_string());
        });
    }
    assert_eq!(
        seen.into_inner(),
        ["name: Zoë Brontë\n", "", "  weight:  1.250kg  "],
        "every input that is text, the empty one too, should reach the parser exactly as it came"
    );
}

#[test]
fn the_target_leaves_bytes_that_are_not_text_alone() {
    let calls = Cell::new(0);
    for bytes in [
        &b"name: \xff\xfe"[..],
        &[0xc3],
        &[0x80, b'a'],
        &[0xf0, 0x9f],
    ] {
        fuzz_one(bytes, |_| calls.set(calls.get() + 1));
    }
    assert_eq!(
        calls.get(),
        0,
        "none of these is UTF-8, so none should reach a parser that takes text, and the target shouldn't panic either"
    );
}

#[test]
fn the_target_lets_a_panic_in_the_parser_through() {
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
        fuzz_one(b"name: Ada Lovelace", |_| panic!("the parser fell over"));
    }));
    let Err(payload) = outcome else {
        panic!(
            "a panic in the parser is the bug the fuzzer is looking for: the target must let it through, not catch it"
        );
    };
    assert_eq!(
        payload.downcast_ref::<&str>().copied(),
        Some("the parser fell over"),
        "the panic that comes out of the target should be the parser's own"
    );
}

#[test]
fn first_crash_is_none_when_nothing_panics() {
    let calls = Cell::new(0);
    let inputs: Vec<Vec<u8>> = ["one", "two", "three", "four"]
        .map(|s| s.as_bytes().to_vec())
        .into();
    let found = first_crash(inputs, |_| calls.set(calls.get() + 1));
    assert_eq!(found, None);
    assert_eq!(calls.get(), 4, "the target should run once for each input");
}

#[test]
fn first_crash_returns_the_first_input_that_panics_and_stops_there() {
    let calls = Cell::new(0);
    let inputs: Vec<Vec<u8>> = ["fine", "bang!", "also bang!", "fine again"]
        .map(|s| s.as_bytes().to_vec())
        .into();
    let found = first_crash(inputs, |data| {
        calls.set(calls.get() + 1);
        if data.contains(&b'!') {
            panic!(
                "the target fell over on {:?}",
                String::from_utf8_lossy(data)
            );
        }
    });
    assert_eq!(found, Some(b"bang!".to_vec()));
    assert_eq!(
        calls.get(),
        2,
        "first_crash should stop at the first panic, not run the inputs after it"
    );
}

/// What a scan of `inputs` should find in `parse_label`, worked out the
/// long way: the first input that is text and makes it panic.
fn first_input_parse_label_panics_on(inputs: &[Vec<u8>]) -> Option<Vec<u8>> {
    inputs
        .iter()
        .find(|data| match std::str::from_utf8(data) {
            Ok(text) => panic::catch_unwind(AssertUnwindSafe(|| parse_label(text))).is_err(),
            Err(_) => false,
        })
        .cloned()
}

#[test]
fn a_scan_finds_the_first_input_that_crashes_parse_label() {
    let inputs = scanner_inputs(SEED, SCAN);
    let expected = first_input_parse_label_panics_on(&inputs);
    let found = first_crash(inputs, |data| {
        fuzz_one(data, |text| {
            let _ = parse_label(text);
        })
    });
    assert_eq!(
        found.as_deref().map(String::from_utf8_lossy),
        expected.as_deref().map(String::from_utf8_lossy),
        "the scan should report the first input that makes parse_label panic, or None if there isn't one"
    );
}
