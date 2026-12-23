//! Checks that a regression test has been written. Whether it is a *good*
//! one is checked separately: `tests/regression.rs` is run against the
//! original source, where it must fail, and against yours, where it must pass.

use std::fs;
use std::path::Path;

fn regression_source() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/regression.rs");
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()))
}

#[test]
fn regression_test_file_exists() {
    assert!(!regression_source().trim().is_empty());
}

#[test]
fn regression_file_contains_at_least_one_test() {
    assert!(
        regression_source().contains("#[test]"),
        "tests/regression.rs needs at least one #[test] function"
    );
}

#[test]
fn regression_tests_go_through_the_public_api() {
    assert!(
        regression_source().contains("sepval::"),
        "tests/regression.rs should use the library the way a user does, through `sepval::`"
    );
}

#[test]
fn regression_tests_are_named_for_behaviour_not_the_issue_number() {
    let source = regression_source();
    let offenders: Vec<&str> = source
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("fn "))
        .filter(|line| line.contains("issue") || line.contains("87"))
        .collect();
    assert!(
        offenders.is_empty(),
        "CONTRIBUTING.md asks for behaviour names; rename {offenders:?}"
    );
}
