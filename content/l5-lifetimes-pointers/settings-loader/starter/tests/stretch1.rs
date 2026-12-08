use std::error::Error;

use l5_settings_loader::{load, BadNumber, OutOfRange};

/// Every message in an error's chain: the error's own, then its source's,
/// and so on until an error has no source.
fn chain(err: &dyn Error) -> Vec<String> {
    let mut messages = vec![err.to_string()];
    let mut next = err.source();
    while let Some(cause) = next {
        messages.push(cause.to_string());
        next = cause.source();
    }
    messages
}

fn parse_failure(text: &str) -> std::num::ParseIntError {
    text.parse::<u32>().unwrap_err()
}

#[test]
fn out_of_range_is_an_error_that_fits_in_a_box() {
    let err = OutOfRange {
        key: String::from("timeout"),
        value: 900,
        min: 1,
        max: 300,
    };
    assert_eq!(err.to_string(), "timeout must be from 1 to 300, not 900");
    let boxed: Box<dyn Error> = Box::new(err.clone());
    assert_eq!(format!("{err:?}"), format!("{boxed:?}"));
    assert!(boxed.source().is_none());
}

#[test]
fn bad_number_says_which_setting_and_keeps_the_cause() {
    let err = BadNumber {
        key: String::from("workers"),
        cause: parse_failure("lots"),
    };
    assert_eq!(err.to_string(), "workers is not a valid number");
    let boxed: Box<dyn Error> = Box::new(err);
    assert_eq!(
        chain(boxed.as_ref()),
        [
            "workers is not a valid number",
            "invalid digit found in string"
        ]
    );
}

#[test]
fn load_reports_a_bad_number_with_its_cause() {
    let err = load("workers = lots").unwrap_err();
    assert_eq!(
        chain(err.as_ref()),
        [
            "workers is not a valid number",
            "invalid digit found in string"
        ]
    );
    let err = load("verbose = true\ntimeout = 99999999999").unwrap_err();
    assert_eq!(
        chain(err.as_ref()),
        [
            "timeout is not a valid number",
            "number too large to fit in target type"
        ]
    );
}

#[test]
fn errors_with_nothing_behind_them_have_no_source() {
    for text in ["timeout = 900", "colour = blue", "workers"] {
        let err = load(text).unwrap_err();
        assert_eq!(chain(err.as_ref()).len(), 1, "for {text:?}");
    }
}
