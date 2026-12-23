/// One frame from the sensor.
#[derive(Debug, Clone, Copy)]
pub struct Reading {
    sensor: u16,
    sequence: u32,
    smoke: u16,
    carbon_monoxide: u16,
    fahrenheit_tenths: i16,
    #[cfg_attr(
        not(feature = "celsius"),
        expect(dead_code, reason = "only the celsius feature reads it")
    )]
    celsius_tenths: i16,
    humidity: u8,
    battery_mv: u16,
}

impl Reading {
    /// Builds a reading from the eight fields of a frame, in the order the
    /// sensor sends them. Temperatures are in tenths of a degree, so 986 is
    /// 98.6 degrees.
    #[expect(
        clippy::too_many_arguments,
        reason = "the arguments are the frame's eight fields, in the sensor's order"
    )]
    pub fn from_frame(
        sensor: u16,
        sequence: u32,
        smoke: u16,
        carbon_monoxide: u16,
        fahrenheit_tenths: i16,
        celsius_tenths: i16,
        humidity: u8,
        battery_mv: u16,
    ) -> Reading {
        Reading {
            sensor,
            sequence,
            smoke,
            carbon_monoxide,
            fahrenheit_tenths,
            celsius_tenths,
            humidity,
            battery_mv,
        }
    }

    /// Which sensor sent the frame.
    pub fn sensor(&self) -> u16 {
        self.sensor
    }

    /// The frame's number: each frame from a sensor is one more than the last.
    pub fn sequence(&self) -> u32 {
        self.sequence
    }

    /// Smoke density, from 0 (clean air) to 1000.
    pub fn smoke(&self) -> u16 {
        self.smoke
    }

    /// Carbon monoxide, in parts per million.
    pub fn carbon_monoxide(&self) -> u16 {
        self.carbon_monoxide
    }

    /// The temperature in degrees Fahrenheit.
    pub fn fahrenheit(&self) -> f32 {
        tenths(self.fahrenheit_tenths)
    }

    /// The temperature in degrees Celsius, as the sensor measured it.
    #[cfg(feature = "celsius")]
    pub fn celsius(&self) -> f32 {
        tenths(self.celsius_tenths)
    }

    /// Relative humidity, in percent.
    pub fn humidity(&self) -> u8 {
        self.humidity
    }

    /// The battery's voltage, in millivolts.
    pub fn battery_mv(&self) -> u16 {
        self.battery_mv
    }
}

/// Tenths of a degree as degrees.
fn tenths(value: i16) -> f32 {
    f32::from(value) / 10.0
}

#[cfg(test)]
mod tests {
    use super::tenths;

    #[test]
    fn tenths_become_degrees() {
        assert_eq!(tenths(986), 98.6);
        assert_eq!(tenths(-55), -5.5);
        assert_eq!(tenths(0), 0.0);
    }
}
