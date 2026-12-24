//! Times of day, to the minute.

use std::fmt;
use std::str::FromStr;

use crate::duration::Duration;
use crate::error::ErrorKind;
use crate::parse::read_digits;

/// A time of day to the minute, from 00:00 to 23:59.
///
/// An entry that runs past midnight is written as two entries, one on each
/// day, so there is no 24:00.
///
/// ```
/// use hourline_core::{Duration, TimeOfDay};
///
/// let start: TimeOfDay = "9:15".parse()?;
/// let end: TimeOfDay = "10:45".parse()?;
/// assert_eq!(start.to_string(), "09:15");
/// assert_eq!(start.until(end), Some(Duration::from_minutes(90)));
/// assert_eq!(end.until(start), None);
/// # Ok::<(), hourline_core::ErrorKind>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeOfDay {
    minutes: u16,
}

impl TimeOfDay {
    /// Midnight at the start of the day.
    pub const MIDNIGHT: TimeOfDay = TimeOfDay { minutes: 0 };

    /// The time `hour`:`minute`, or `None` unless the hour is 0 to 23 and the
    /// minute 0 to 59.
    pub fn new(hour: u8, minute: u8) -> Option<TimeOfDay> {
        (hour < 24 && minute < 60).then(|| TimeOfDay {
            minutes: u16::from(hour) * 60 + u16::from(minute),
        })
    }

    /// The hour, 0 to 23.
    pub fn hour(self) -> u8 {
        (self.minutes / 60) as u8
    }

    /// The minute past the hour, 0 to 59.
    pub fn minute(self) -> u8 {
        (self.minutes % 60) as u8
    }

    /// How many minutes this is after midnight.
    pub fn minutes_since_midnight(self) -> u16 {
        self.minutes
    }

    /// The time from this one to `end`, or `None` unless `end` is later.
    pub fn until(self, end: TimeOfDay) -> Option<Duration> {
        (end > self).then(|| Duration::from_minutes(u32::from(end.minutes - self.minutes)))
    }
}

impl fmt::Display for TimeOfDay {
    /// Writes the time as `HH:MM`, such as `09:05`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour(), self.minute())
    }
}

impl FromStr for TimeOfDay {
    type Err = ErrorKind;

    /// Reads `H:MM` or `HH:MM` on the 24-hour clock, such as `9:05` or
    /// `17:30`.
    fn from_str(text: &str) -> Result<TimeOfDay, ErrorKind> {
        let invalid = || ErrorKind::InvalidTime(text.to_string());
        let (hour, minute) = text.split_once(':').ok_or_else(invalid)?;
        if !(1..=2).contains(&hour.len()) || minute.len() != 2 {
            return Err(invalid());
        }
        let hour = read_digits(hour).ok_or_else(invalid)?;
        let minute = read_digits(minute).ok_or_else(invalid)?;
        TimeOfDay::new(hour as u8, minute as u8).ok_or_else(invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_24_hour_clock() {
        assert_eq!("09:05".parse(), Ok(TimeOfDay::new(9, 5).unwrap()));
        assert_eq!("9:05".parse(), Ok(TimeOfDay::new(9, 5).unwrap()));
        assert_eq!("23:59".parse::<TimeOfDay>().unwrap().to_string(), "23:59");
        assert_eq!("0:00".parse(), Ok(TimeOfDay::MIDNIGHT));
    }

    #[test]
    fn refuses_times_that_are_not_on_the_clock() {
        for text in [
            "24:00", "12:60", "9:5", "009:00", "9.30", "", ":30", "-1:00",
        ] {
            assert_eq!(
                text.parse::<TimeOfDay>(),
                Err(ErrorKind::InvalidTime(text.to_string())),
                "{text}"
            );
        }
    }

    #[test]
    fn measures_forwards_only() {
        let nine = TimeOfDay::new(9, 0).unwrap();
        let ten = TimeOfDay::new(10, 0).unwrap();
        assert_eq!(nine.until(ten), Some(Duration::from_minutes(60)));
        assert_eq!(nine.until(nine), None);
    }
}
