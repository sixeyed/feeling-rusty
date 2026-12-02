//! Summaries for a small weather station.
//!
//! Temperatures arrive as whole numbers of tenths of a degree Celsius, so
//! `215` means 21.5C. Rainfall is in millimetres and wind direction is in
//! degrees clockwise from north.
//!
//! ```
//! use l1_weather_station::{highest, lowest, summary};
//!
//! let readings = [-15, 30, 85];
//! assert_eq!(lowest(&readings), -15);
//! assert_eq!(highest(&readings), 85);
//! assert_eq!(
//!     summary(&readings),
//!     "3 readings: low -1.5C, high 8.5C, mean 3.3C, frosts 1"
//! );
//! ```

// House rule: debugging macros don't get shipped. Leave this line alone.
#![deny(clippy::dbg_macro)]
#![deny(missing_docs)]

/// Readings below this, in tenths of a degree, count as a frost.
pub const FROST_POINT: i32 = 0;

/// How many tenths make one degree.
pub const TENTHS_PER_DEGREE: f64 = 10.0;

/// A day with less rain than this, in millimetres, counts as dry.
pub const DRY_DAY_LIMIT_MM: f64 = 0.2;

/// Degrees in a full turn of the wind vane.
pub const FULL_CIRCLE: u32 = 360;

/// The eight compass points, clockwise from north.
pub static COMPASS_POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

/// Returns the lowest reading.
///
/// An empty slice has no lowest reading, so the answer is [`i32::MAX`]: the
/// one value no real reading can be below.
///
/// ```
/// use l1_weather_station::lowest;
///
/// assert_eq!(lowest(&[30, -15, 85]), -15);
/// assert_eq!(lowest(&[]), i32::MAX);
/// ```
pub fn lowest(readings: &[i32]) -> i32 {
    let mut low = i32::MAX;
    for &reading in readings {
        if reading < low {
            low = reading;
        }
    }
    low
}

/// Returns the highest reading, or [`i32::MIN`] for an empty slice.
pub fn highest(readings: &[i32]) -> i32 {
    let mut high = i32::MIN;
    for &reading in readings {
        if reading > high {
            high = reading;
        }
    }
    high
}

/// Returns the gap between the highest and the lowest reading.
///
/// The gap between two `i32`s can be too big for an `i32`, so the result is
/// a `u32`, which always has room. An empty slice has a spread of 0.
///
/// ```
/// use l1_weather_station::spread;
///
/// assert_eq!(spread(&[-15, 30, 85]), 100);
/// assert_eq!(spread(&[i32::MIN, i32::MAX]), u32::MAX);
/// ```
pub fn spread(readings: &[i32]) -> u32 {
    if readings.is_empty() {
        return 0;
    }
    highest(readings).abs_diff(lowest(readings))
}

/// Returns the mean of the readings, in the same unit as the readings.
///
/// The mean of no readings is [`f64::NAN`]. Test for it with
/// [`f64::is_nan`], because NaN is not equal to anything, itself included.
pub fn mean(readings: &[i32]) -> f64 {
    if readings.is_empty() {
        return f64::NAN;
    }
    // An i64 can hold the sum of any slice of i32s that fits in memory.
    let mut total: i64 = 0;
    for &reading in readings {
        total += reading as i64;
    }
    total as f64 / readings.len() as f64
}

/// Returns `true` if the reading is below [`FROST_POINT`].
pub fn is_frost(reading: i32) -> bool {
    reading < FROST_POINT
}

/// Counts the readings that are frosts.
pub fn frost_count(readings: &[i32]) -> usize {
    let mut count = 0;
    for &reading in readings {
        if is_frost(reading) {
            count += 1;
        }
    }
    count
}

/// Converts a reading in tenths of a degree to degrees.
pub fn to_degrees(tenths: i32) -> f64 {
    tenths as f64 / TENTHS_PER_DEGREE
}

/// Counts the days with less than [`DRY_DAY_LIMIT_MM`] of rain.
pub fn dry_days(rain_mm: &[f64]) -> usize {
    let mut days = 0;
    for &amount in rain_mm {
        if amount < DRY_DAY_LIMIT_MM {
            days += 1;
        }
    }
    days
}

/// Returns the compass point nearest to a wind direction in degrees.
///
/// Directions of a full circle or more wrap round.
///
/// ```
/// use l1_weather_station::compass_point;
///
/// assert_eq!(compass_point(90), "E");
/// assert_eq!(compass_point(350), "N");
/// ```
pub fn compass_point(degrees: u32) -> &'static str {
    let sector = FULL_CIRCLE / COMPASS_POINTS.len() as u32;
    // Adding half a sector first turns rounding down into rounding to nearest.
    let index = (degrees % FULL_CIRCLE + sector / 2) / sector;
    COMPASS_POINTS[index as usize % COMPASS_POINTS.len()]
}

/// Describes a set of temperature readings in one line, in degrees.
///
/// Returns `"no readings"` for an empty slice.
pub fn summary(readings: &[i32]) -> String {
    if readings.is_empty() {
        return String::from("no readings");
    }
    format!(
        "{} readings: low {:.1}C, high {:.1}C, mean {:.1}C, frosts {}",
        readings.len(),
        to_degrees(lowest(readings)),
        to_degrees(highest(readings)),
        mean(readings) / TENTHS_PER_DEGREE,
        frost_count(readings)
    )
}
