//! Core: attributes that change what the compiler tells the alarm's users.

// Three of these tests are checked when the file is built, not when it runs.
// An `#[expect]` that nothing fulfils is an error here, and so is a `match`
// arm that can never be reached.
#![deny(unfulfilled_lint_expectations, unreachable_patterns)]

use std::fs;
use std::path::{Path, PathBuf};

use l10_smoke_alarm::{Alarm, Alert, Reading};

/// A frame from sensor 1 with the given smoke, carbon monoxide and
/// temperature, in tenths of a degree Fahrenheit.
fn frame(smoke: u16, carbon_monoxide: u16, fahrenheit_tenths: i16) -> Reading {
    Reading::from_frame(
        1,
        1,
        smoke,
        carbon_monoxide,
        fahrenheit_tenths,
        210,
        45,
        2900,
    )
}

#[test]
fn smoke_then_carbon_monoxide_then_heat() {
    let alarm = Alarm::new();
    assert_eq!(alarm.check(&frame(20, 0, 700)), Alert::Quiet);
    assert_eq!(alarm.check(&frame(450, 80, 1500)), Alert::Smoke);
    assert_eq!(alarm.check(&frame(20, 80, 1500)), Alert::CarbonMonoxide);
    assert_eq!(alarm.check(&frame(20, 0, 1500)), Alert::Heat);
}

#[test]
#[expect(
    unused_must_use,
    reason = "this only builds once ignoring check's answer is a warning"
)]
fn ignoring_what_check_says_is_a_warning() {
    let alarm = Alarm::new();
    alarm.check(&frame(450, 0, 700));
}

#[test]
#[expect(
    deprecated,
    reason = "this only builds once is_smoky is deprecated, and it must still work"
)]
fn is_smoky_is_deprecated_and_still_answers() {
    let alarm = Alarm::new();
    assert!(alarm.is_smoky(&frame(450, 0, 700)));
    assert!(!alarm.is_smoky(&frame(20, 80, 1500)));
}

/// What a crate that uses the alarm writes for each alert. The `_` arm only
/// builds once `Alert` is `#[non_exhaustive]`: before that it is unreachable.
fn siren(alert: Alert) -> &'static str {
    match alert {
        Alert::Quiet => "off",
        Alert::Smoke | Alert::Heat => "fire",
        Alert::CarbonMonoxide => "carbon monoxide",
        _ => "check the manual",
    }
}

#[test]
fn other_crates_leave_room_for_new_alerts() {
    let alarm = Alarm::new();
    assert_eq!(siren(alarm.check(&frame(20, 0, 700))), "off");
    assert_eq!(siren(alarm.check(&frame(20, 80, 700))), "carbon monoxide");
}

#[test]
fn lib_rs_still_warns_about_allow_attributes() {
    let lib = include_str!("../src/lib.rs");
    for lint in [
        "#![warn(clippy::allow_attributes)]",
        "#![warn(clippy::allow_attributes_without_reason)]",
    ] {
        assert!(
            lib.lines().any(|line| line.trim() == lint),
            "keep `{lint}` at the top of src/lib.rs: it's how clippy checks this stage"
        );
    }
}

/// Every `.rs` file under `dir`, with its path and its text.
fn rust_files(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).expect("src/ can be read") {
        let path = entry.expect("src/ can be read").path();
        if path.is_dir() {
            found.extend(rust_files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let text = fs::read_to_string(&path).expect("a file in src/ can be read");
            found.push((path, text));
        }
    }
    found
}

#[test]
fn no_lint_is_allowed_anywhere_else() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (path, text) in rust_files(&root.join("src")) {
        assert!(
            !text.contains("allow("),
            "{} has an allow: use #[expect(..., reason = \"...\")] instead",
            path.strip_prefix(root).unwrap_or(&path).display()
        );
    }
    let manifest = fs::read_to_string(root.join("Cargo.toml")).expect("Cargo.toml can be read");
    assert!(
        !manifest.contains("\"allow\"") && !manifest.contains("'allow'"),
        "Cargo.toml allows a lint: use #[expect(..., reason = \"...\")] in the code instead"
    );
    for config in [
        "clippy.toml",
        ".clippy.toml",
        ".cargo/config.toml",
        ".cargo/config",
    ] {
        assert!(
            !root.join(config).exists(),
            "{config} changes what the lints check: this stage is about the attributes in the code"
        );
    }
}
