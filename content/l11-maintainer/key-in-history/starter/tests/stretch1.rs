//! `hourline invoice` takes the Tallowbook key from `TALLOWBOOK_KEY` when it
//! runs, through `Io`'s `env`, so the key is in no file and in no binary,
//! and a missing key is an error that says what to set.
//!
//! The environment is passed in, so no test sets a real environment variable.

use hourline_cli::{run, CliError, Io};

/// A timesheet with an hour for acme and an hour for someone else.
const SHEET: &str = "2026-12-14\n09:00-10:00 acme/website Header\n10:00-11:00 bramble/api Review\n";

/// Runs the command with `args` on `SHEET`, with `TALLOWBOOK_KEY` set to
/// `key` (or not set, for `None`) and no other environment variable.
fn hourline(args: &[&str], key: Option<&str>) -> (Result<(), CliError>, String) {
    let mut stdin = SHEET.as_bytes();
    let mut stdout = Vec::new();
    let env = |name: &str| {
        if name == "TALLOWBOOK_KEY" {
            key.map(str::to_string)
        } else {
            None
        }
    };
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: "2026-12-16".parse().expect("a date"),
        env: &env,
    };
    let result = run(args, &mut io);
    (result, String::from_utf8(stdout).expect("UTF-8 output"))
}

#[test]
fn the_key_comes_from_tallowbook_key_when_hourline_runs() {
    let (result, output) = hourline(
        &["invoice", "--project", "acme", "-"],
        Some("not-a-real-key"),
    );
    result.expect("the invoice runs with a key in TALLOWBOOK_KEY");
    assert_eq!(
        output,
        "tallowbook-import 1\n\
         key not-a-real-key\n\
         client acme\n\
         from 2026-12-14\n\
         to 2026-12-14\n\
         line acme/website 1.00\n\
         total 1.00\n"
    );
    let (result, output) = hourline(&["invoice", "--project", "acme", "-"], Some("another-key"));
    result.expect("the invoice runs with another key");
    assert!(
        output.contains("\nkey another-key\n"),
        "the import file should carry whichever key TALLOWBOOK_KEY holds:\n{output}"
    );
}

#[test]
fn a_missing_key_is_an_error_that_says_what_to_set() {
    let (result, output) = hourline(&["invoice", "--project", "acme", "-"], None);
    let error = match result {
        Ok(()) => {
            panic!("with no TALLOWBOOK_KEY, `hourline invoice` should fail, not print:\n{output}")
        }
        Err(error) => error.to_string(),
    };
    assert!(
        error.contains("TALLOWBOOK_KEY"),
        "the error should name the variable to set, TALLOWBOOK_KEY, so whoever sees it knows \
         what to do: {error}"
    );
    assert_eq!(
        output, "",
        "nothing should be printed when there's no key, not even part of an import file"
    );
}

#[test]
fn an_empty_key_counts_as_missing() {
    for empty in ["", "  "] {
        let (result, output) = hourline(&["invoice", "--project", "acme", "-"], Some(empty));
        let error = match result {
            Ok(()) => panic!(
                "TALLOWBOOK_KEY={empty:?} isn't a key, so `hourline invoice` should fail as it \
                 does with no TALLOWBOOK_KEY, not print:\n{output}"
            ),
            Err(error) => error.to_string(),
        };
        assert!(error.contains("TALLOWBOOK_KEY"), "{error}");
    }
}

#[test]
fn the_other_commands_need_no_key() {
    let (result, output) = hourline(&["total", "-"], None);
    result.expect("`hourline total` runs without TALLOWBOOK_KEY");
    assert_eq!(output, "2h 00m\n");
}
