use std::error::Error;
use std::fmt;

use l5_settings_loader::stretch2::{advice, load_or_default};
use l5_settings_loader::{load, BadNumber, OutOfRange, Settings};

/// An error that is not an `OutOfRange`, with exactly the message one has.
#[derive(Debug)]
struct Lookalike;

impl fmt::Display for Lookalike {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "timeout must be from 1 to 300, not 900")
    }
}

impl Error for Lookalike {}

#[test]
fn load_or_default_skips_a_number_out_of_range() {
    let result: Result<Settings, Box<dyn Error>> =
        load_or_default("workers = 8\ntimeout = 900\nverbose = true");
    let settings = result.expect("out of range is not fatal");
    assert_eq!(
        settings,
        Settings {
            workers: 8,
            timeout: 30,
            verbose: true
        }
    );
    // The setting keeps the value it had before the bad line.
    let settings = load_or_default("workers = 8\nworkers = 100").expect("not fatal");
    assert_eq!(settings.workers, 8);
}

#[test]
fn load_or_default_stops_at_any_other_error() {
    let err = load_or_default("timeout = 900\nworkers = lots").unwrap_err();
    assert_eq!(err.to_string(), "workers is not a valid number");
    let err = load_or_default("colour = blue\ntimeout = 900").unwrap_err();
    assert_eq!(err.to_string(), "unknown setting \"colour\"");
    // A line pasted from the documentation: whatever its key says, nobody
    // knows it.
    let err = load_or_default("timeout must be from 1 to 300 = 30").unwrap_err();
    assert_eq!(
        err.to_string(),
        "unknown setting \"timeout must be from 1 to 300\""
    );
}

#[test]
fn advice_for_a_number_out_of_range_gives_the_range() {
    let err = load("workers = 100").unwrap_err();
    assert_eq!(advice(&*err), "set workers to a number from 1 to 64");
    let err = OutOfRange {
        key: String::from("retries"),
        value: 12,
        min: 0,
        max: 5,
    };
    assert_eq!(advice(&err), "set retries to a number from 0 to 5");
}

#[test]
fn advice_for_a_bad_number_asks_for_digits() {
    let err = load("timeout = soon").unwrap_err();
    assert_eq!(advice(&*err), "set timeout to a whole number");
    let err = BadNumber {
        key: String::from("retries"),
        cause: "x".parse::<u32>().unwrap_err(),
    };
    assert_eq!(advice(&err), "set retries to a whole number");
}

#[test]
fn advice_for_anything_else_is_its_message() {
    let err = load("colour = blue").unwrap_err();
    assert_eq!(advice(&*err), "unknown setting \"colour\"");
    let err = load("verbose = yes").unwrap_err();
    assert_eq!(advice(&*err), "provided string was not `true` or `false`");
}

#[test]
fn advice_goes_by_the_type_of_the_error_not_its_message() {
    let boxed: Box<dyn Error> = Box::new(Lookalike);
    assert_eq!(advice(&*boxed), "timeout must be from 1 to 300, not 900");
}
