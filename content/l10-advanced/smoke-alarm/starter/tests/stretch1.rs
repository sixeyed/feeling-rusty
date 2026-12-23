//! Stretch 1, without the `celsius` feature: the crate builds and works as
//! before, and has no Celsius API.

use l10_smoke_alarm::{Alarm, Alert, Reading};

fn frame(fahrenheit_tenths: i16, celsius_tenths: i16) -> Reading {
    Reading::from_frame(4, 1, 20, 0, fahrenheit_tenths, celsius_tenths, 45, 2900)
}

#[test]
fn celsius_is_off_unless_asked_for() {
    let on = cfg!(feature = "celsius");
    assert!(
        !on,
        "this file runs without --features celsius, so the feature mustn't be on by default"
    );
}

#[test]
fn fahrenheit_and_the_heat_limit_work_as_before() {
    let alarm = Alarm::new().heat_limit_f(134.6);
    assert_eq!(frame(986, 370).fahrenheit(), 98.6);
    assert_eq!(alarm.check(&frame(1355, 575)), Alert::Heat);
    assert_eq!(alarm.check(&frame(1330, 561)), Alert::Quiet);
}

/// Only built without the feature, where there should be no `celsius`.
#[cfg(not(feature = "celsius"))]
mod without_the_feature {
    use super::frame;
    use l10_smoke_alarm::Reading;

    /// Stands in for `Reading::celsius` when the crate has no such method. A
    /// method of the type's own always wins over a trait's, so this one is
    /// only called when `Reading` has no `celsius` of its own.
    trait NoCelsiusHere {
        fn celsius(&self) -> f32 {
            f32::NAN
        }
    }

    impl NoCelsiusHere for Reading {}

    #[test]
    fn there_is_no_celsius_method() {
        let found = frame(986, 370).celsius();
        assert!(
            found.is_nan(),
            "Reading::celsius answered {found} without the celsius feature: it should only exist with it"
        );
    }
}

/// Only built without the feature, where there should be no `heat_limit_c`.
#[cfg(not(feature = "celsius"))]
mod no_celsius_limit {
    use super::frame;
    use l10_smoke_alarm::{Alarm, Alert};

    /// Stands in for `Alarm::heat_limit_c`, leaving the alarm as it was.
    trait NoCelsiusLimitHere: Sized {
        fn heat_limit_c(self, _degrees: f32) -> Self {
            self
        }
    }

    impl NoCelsiusLimitHere for Alarm {}

    #[test]
    fn there_is_no_heat_limit_c_method() {
        let alarm = Alarm::new().heat_limit_c(0.0);
        assert_eq!(
            alarm.check(&frame(700, 211)),
            Alert::Quiet,
            "Alarm::heat_limit_c changed the limit without the celsius feature: it should only exist with it"
        );
    }
}
