use crate::Reading;

/// What an alarm makes of a reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

    /// What this reading calls for. Smoke comes first, then carbon monoxide,
    /// then heat.
    pub fn check(&self, reading: &Reading) -> Alert {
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
    pub fn is_smoky(&self, reading: &Reading) -> bool {
        reading.smoke() >= self.smoke_limit
    }
}
