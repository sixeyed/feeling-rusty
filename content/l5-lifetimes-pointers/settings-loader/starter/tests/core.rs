use std::error::Error;

use l5_settings_loader::{apply_line, load, Settings};

#[test]
fn load_reads_every_setting() {
    let text = "# the live server\nworkers = 8\n\n  timeout=120  \nverbose = true\n";
    let result: Result<Settings, Box<dyn Error>> = load(text);
    let settings = result.expect("the settings should load");
    assert_eq!(
        settings,
        Settings {
            workers: 8,
            timeout: 120,
            verbose: true
        }
    );
}

#[test]
fn load_keeps_the_defaults_for_settings_not_given() {
    let settings = load("timeout = 5\ntimeout = 10").expect("the settings should load");
    assert_eq!(
        settings,
        Settings {
            timeout: 10,
            ..Settings::default()
        }
    );
    assert_eq!(load("").expect("empty text is fine"), Settings::default());
}

#[test]
fn apply_line_changes_one_setting() {
    let mut settings = Settings::default();
    let result: Result<(), Box<dyn Error>> = apply_line(&mut settings, "verbose = true");
    assert!(result.is_ok());
    assert!(settings.verbose);
    assert!(apply_line(&mut settings, "# workers = 2").is_ok());
    assert_eq!(settings.workers, 4);
}

#[test]
fn a_line_with_no_equals_sign_is_an_error() {
    let err: Box<dyn Error> = load("workers = 8\nverbose true").unwrap_err();
    assert_eq!(err.to_string(), "no '=' in \"verbose true\"");
}

#[test]
fn an_unknown_setting_is_an_error() {
    let err = load("colour = blue").unwrap_err();
    assert_eq!(err.to_string(), "unknown setting \"colour\"");
}

#[test]
fn values_that_do_not_parse_are_errors() {
    assert!(load("workers = lots").is_err());
    assert!(load("timeout = -5").is_err());
    let err = load("verbose = yes").unwrap_err();
    assert_eq!(err.to_string(), "provided string was not `true` or `false`");
}

#[test]
fn a_number_out_of_range_is_an_error() {
    let err = load("timeout = 900").unwrap_err();
    assert_eq!(err.to_string(), "timeout must be from 1 to 300, not 900");
    let err = load("workers = 0").unwrap_err();
    assert_eq!(err.to_string(), "workers must be from 1 to 64, not 0");
}
