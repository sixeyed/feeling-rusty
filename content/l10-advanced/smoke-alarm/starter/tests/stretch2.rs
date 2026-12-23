//! Stretch 2: what the build was built with, and checks that only debug
//! builds make. It runs without the `celsius` feature; `stretch2_celsius.rs`
//! runs with it.

use l10_smoke_alarm::{build_info, Alarm, Alert, Reading};

fn numbered(sequence: u32) -> Reading {
    Reading::from_frame(7, sequence, 20, 0, 700, 211, 45, 2900)
}

#[test]
fn build_info_says_how_the_crate_was_built() {
    let celsius = if cfg!(feature = "celsius") {
        "on"
    } else {
        "off"
    };
    let checks = if cfg!(debug_assertions) { "on" } else { "off" };
    let expected = format!(
        "smoke alarm {}, celsius {celsius}, sequence checks {checks}",
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(build_info(), expected);
}

#[test]
fn readings_in_order_and_repeated_readings_are_fine() {
    let alarm = Alarm::new();
    for sequence in [1, 2, 2, 5, 900] {
        assert_eq!(alarm.check(&numbered(sequence)), Alert::Quiet);
    }
}

#[test]
fn each_alarm_keeps_its_own_count() {
    let kitchen = Alarm::new();
    let hall = Alarm::new();
    assert_eq!(kitchen.check(&numbered(40)), Alert::Quiet);
    assert_eq!(hall.check(&numbered(3)), Alert::Quiet);
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "reading 7 arrived after reading 9")]
fn a_reading_out_of_order_panics_in_a_debug_build() {
    let alarm = Alarm::new();
    let _ = alarm.check(&numbered(9));
    let _ = alarm.check(&numbered(7));
}

#[test]
#[cfg(not(debug_assertions))]
fn a_reading_out_of_order_is_trusted_in_a_release_build() {
    let alarm = Alarm::new();
    assert_eq!(alarm.check(&numbered(9)), Alert::Quiet);
    assert_eq!(alarm.check(&numbered(7)), Alert::Quiet);
}
