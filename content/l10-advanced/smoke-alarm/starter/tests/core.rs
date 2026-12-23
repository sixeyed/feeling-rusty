//! Core: attributes that change what the compiler tells the alarm's users.

// Three of these tests are checked when the file is built, not when it runs.
// An `#[expect]` that nothing fulfils is an error here, and so is a `match`
// arm that can never be reached.
#![deny(unfulfilled_lint_expectations, unreachable_patterns)]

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
