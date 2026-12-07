use std::error::Error;

use l5_settings_loader::stretch3::{read_settings, LoadError};
use l5_settings_loader::{load, BadNumber, OutOfRange, Settings};

#[test]
fn read_settings_reads_good_text() {
    let result: Result<Settings, LoadError> = read_settings("workers = 2\nverbose = true");
    assert_eq!(
        result,
        Ok(Settings {
            workers: 2,
            verbose: true,
            ..Settings::default()
        })
    );
}

#[test]
fn read_settings_gives_back_the_precise_error() {
    assert_eq!(
        read_settings("timeout = 900"),
        Err(LoadError::OutOfRange(OutOfRange {
            key: String::from("timeout"),
            value: 900,
            min: 1,
            max: 300,
        }))
    );
    assert_eq!(
        read_settings("workers = lots"),
        Err(LoadError::BadNumber(BadNumber {
            key: String::from("workers"),
            cause: "lots".parse::<u32>().unwrap_err(),
        }))
    );
    assert_eq!(
        read_settings("verbose = yes"),
        Err(LoadError::BadFlag("yes".parse::<bool>().unwrap_err()))
    );
}

#[test]
fn read_settings_keeps_the_message_of_anything_else() {
    assert_eq!(
        read_settings("colour = blue"),
        Err(LoadError::Other(String::from("unknown setting \"colour\"")))
    );
    assert_eq!(
        read_settings("workers 8"),
        Err(LoadError::Other(String::from("no '=' in \"workers 8\"")))
    );
}

#[test]
fn callers_can_match_on_the_kind_of_error() {
    let fix = match read_settings("workers = 100") {
        Ok(_) => String::from("nothing"),
        Err(LoadError::OutOfRange(range)) => format!("{} at most", range.max),
        Err(LoadError::BadNumber(bad)) => format!("digits for {}", bad.key),
        Err(LoadError::BadFlag(_)) => String::from("true or false"),
        Err(LoadError::Other(message)) => message,
    };
    assert_eq!(fix, "64 at most");
}

#[test]
fn the_boundary_turns_a_boxed_error_into_a_load_error() {
    // Inside the crate, errors are boxed; `LoadError::from` is the boundary.
    let internal: Result<Settings, Box<dyn Error>> = load("timeout = 0");
    let err = LoadError::from(internal.unwrap_err());
    assert!(matches!(
        err,
        LoadError::OutOfRange(OutOfRange { value: 0, .. })
    ));
    let boxed: Box<dyn Error> = "the disk is on fire".into();
    assert_eq!(
        LoadError::from(boxed),
        LoadError::Other(String::from("the disk is on fire"))
    );
}
