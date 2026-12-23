//! Stretch 1, with the `celsius` feature: the Celsius API is there.
#![cfg(feature = "celsius")]

use l10_smoke_alarm::{Alarm, Alert, Reading};

fn frame(sequence: u32, fahrenheit_tenths: i16, celsius_tenths: i16) -> Reading {
    Reading::from_frame(
        4,
        sequence,
        20,
        0,
        fahrenheit_tenths,
        celsius_tenths,
        45,
        2900,
    )
}

#[test]
fn celsius_is_the_sensors_own_celsius_value() {
    assert_eq!(frame(1, 986, 370).celsius(), 37.0);
    assert_eq!(frame(2, 700, 211).celsius(), 21.1);
}

#[test]
fn celsius_goes_below_freezing() {
    assert_eq!(frame(1, 221, -55).celsius(), -5.5);
}

#[test]
fn a_heat_limit_in_celsius_is_the_same_limit_in_fahrenheit() {
    let alarm = Alarm::new().heat_limit_c(57.0);
    assert_eq!(alarm.check(&frame(1, 1355, 575)), Alert::Heat);
    assert_eq!(alarm.check(&frame(2, 1347, 571)), Alert::Heat);
    assert_eq!(alarm.check(&frame(3, 1344, 569)), Alert::Quiet);
}

#[test]
fn fahrenheit_still_works_with_the_feature_on() {
    let alarm = Alarm::new().heat_limit_f(134.6);
    assert_eq!(frame(1, 986, 370).fahrenheit(), 98.6);
    assert_eq!(alarm.check(&frame(2, 1355, 575)), Alert::Heat);
}
