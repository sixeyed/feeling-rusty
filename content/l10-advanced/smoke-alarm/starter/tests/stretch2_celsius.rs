//! Stretch 2, with the `celsius` feature: the build says so.
#![cfg(feature = "celsius")]

use l10_smoke_alarm::{build_info, Alarm, Alert, Reading};

#[test]
fn build_info_says_celsius_is_on() {
    let checks = if cfg!(debug_assertions) { "on" } else { "off" };
    let expected = format!(
        "smoke alarm {}, celsius on, sequence checks {checks}",
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(build_info(), expected);
}

#[test]
fn a_celsius_limit_and_the_sequence_check_work_together() {
    let alarm = Alarm::new().heat_limit_c(57.0);
    let cool = Reading::from_frame(7, 1, 20, 0, 700, 211, 45, 2900);
    let hot = Reading::from_frame(7, 2, 20, 0, 1355, 575, 45, 2900);
    assert_eq!(alarm.check(&cool), Alert::Quiet);
    assert_eq!(alarm.check(&hot), Alert::Heat);
}
