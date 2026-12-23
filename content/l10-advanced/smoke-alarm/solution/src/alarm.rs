#[cfg(debug_assertions)]
use std::cell::Cell;

use crate::Reading;

/// What an alarm makes of a reading. Later models detect more, so match on
/// it with a `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Alert {
    Quiet,
    Smoke,
    CarbonMonoxide,
    Heat,
}

/// Decides from each reading whether to sound, and why.
#[derive(Debug, Clone)]
pub struct Alarm {
    smoke_limit: u16,
    carbon_monoxide_limit: u16,
    heat_limit: f32,
    /// The last sequence number `check` saw. Debug builds only.
    #[cfg(debug_assertions)]
    last_sequence: Cell<Option<u32>>,
}

impl Default for Alarm {
    fn default() -> Alarm {
        Alarm::new()
    }
}

impl Alarm {
    /// An alarm with the usual limits: smoke 300, carbon monoxide 50 ppm,
    /// heat 135 degrees Fahrenheit.
    pub fn new() -> Alarm {
        Alarm {
            smoke_limit: 300,
            carbon_monoxide_limit: 50,
            heat_limit: 135.0,
            #[cfg(debug_assertions)]
            last_sequence: Cell::new(None),
        }
    }

    /// Sounds for smoke at or over `limit`.
    pub fn smoke_limit(self, limit: u16) -> Alarm {
        Alarm {
            smoke_limit: limit,
            ..self
        }
    }

    /// Sounds for carbon monoxide at or over `ppm`.
    pub fn carbon_monoxide_limit(self, ppm: u16) -> Alarm {
        Alarm {
            carbon_monoxide_limit: ppm,
            ..self
        }
    }

    /// Sounds for a temperature at or over `degrees` Fahrenheit.
    pub fn heat_limit_f(self, degrees: f32) -> Alarm {
        Alarm {
            heat_limit: degrees,
            ..self
        }
    }

    /// Sounds for a temperature at or over `degrees` Celsius.
    #[cfg(feature = "celsius")]
    pub fn heat_limit_c(self, degrees: f32) -> Alarm {
        self.heat_limit_f(degrees * 9.0 / 5.0 + 32.0)
    }

    /// What this reading calls for. Smoke comes first, then carbon monoxide,
    /// then heat.
    ///
    /// # Panics
    ///
    /// In a debug build, if the reading's sequence number is lower than the
    /// last one this alarm checked.
    #[must_use = "an alert nobody looks at is an alarm that never sounds"]
    pub fn check(&self, reading: &Reading) -> Alert {
        #[cfg(debug_assertions)]
        self.check_sequence(reading.sequence());

        if reading.smoke() >= self.smoke_limit {
            Alert::Smoke
        } else if reading.carbon_monoxide() >= self.carbon_monoxide_limit {
            Alert::CarbonMonoxide
        } else if reading.fahrenheit() >= self.heat_limit {
            Alert::Heat
        } else {
            Alert::Quiet
        }
    }

    /// Whether the reading is over the smoke limit. From the first version,
    /// when the alarm knew about nothing but smoke.
    #[deprecated(
        since = "0.4.0",
        note = "use `check`, which reports carbon monoxide and heat as well"
    )]
    pub fn is_smoky(&self, reading: &Reading) -> bool {
        reading.smoke() >= self.smoke_limit
    }

    /// Panics if `sequence` is lower than the last one seen.
    #[cfg(debug_assertions)]
    fn check_sequence(&self, sequence: u32) {
        if let Some(last) = self.last_sequence.get() {
            assert!(
                sequence >= last,
                "reading {sequence} arrived after reading {last}"
            );
        }
        self.last_sequence.set(Some(sequence));
    }
}
