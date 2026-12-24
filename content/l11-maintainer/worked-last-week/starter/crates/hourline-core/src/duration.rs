//! Amounts of time, to the minute.

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign};
use std::str::FromStr;

use crate::error::ErrorKind;
use crate::parse::read_digits;

/// An amount of time, to the minute.
///
/// Timesheets write durations as `1h30m`, `2h`, `45m`, `1:30` or `1.5h`,
/// which all read the same way, and a `Duration` is displayed as `1h 30m`,
/// with the minutes in two digits whenever there are hours.
///
/// ```
/// use hourline_core::Duration;
///
/// let long: Duration = "1h30m".parse()?;
/// assert_eq!(long, "1.5h".parse()?);
/// assert_eq!(long, "90m".parse()?);
/// assert_eq!(long.to_string(), "1h 30m");
/// assert_eq!(Duration::from_minutes(125).to_string(), "2h 05m");
/// assert_eq!(long.decimal().to_string(), "1.50");
/// # Ok::<(), hourline_core::ErrorKind>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Duration {
    minutes: u32,
}

impl Duration {
    /// No time at all.
    pub const ZERO: Duration = Duration { minutes: 0 };

    /// A duration of `minutes` minutes.
    pub const fn from_minutes(minutes: u32) -> Duration {
        Duration { minutes }
    }

    /// A duration of `hours` whole hours.
    pub const fn from_hours(hours: u32) -> Duration {
        Duration {
            minutes: hours * 60,
        }
    }

    /// A duration of `hours` hours and `minutes` minutes. The minutes may be
    /// 60 or more, and are added on as they are.
    pub const fn from_hours_and_minutes(hours: u32, minutes: u32) -> Duration {
        Duration {
            minutes: hours * 60 + minutes,
        }
    }

    /// The whole duration in minutes.
    pub fn minutes(self) -> u32 {
        self.minutes
    }

    /// The duration as whole hours and the minutes left over, such as
    /// `(1, 30)` for 90 minutes.
    pub fn hours_and_minutes(self) -> (u32, u32) {
        (self.minutes / 60, self.minutes % 60)
    }

    /// Whether this is no time at all.
    pub fn is_zero(self) -> bool {
        self.minutes == 0
    }

    /// The duration rounded up to a whole number of `step`s. A zero step
    /// leaves it as it is.
    ///
    /// ```
    /// use hourline_core::Duration;
    ///
    /// let quarter = Duration::from_minutes(15);
    /// assert_eq!(Duration::from_minutes(16).round_up(quarter), Duration::from_minutes(30));
    /// assert_eq!(Duration::from_minutes(30).round_up(quarter), Duration::from_minutes(30));
    /// ```
    pub fn round_up(self, step: Duration) -> Duration {
        if step.is_zero() {
            return self;
        }
        Duration::from_minutes(self.minutes.div_ceil(step.minutes) * step.minutes)
    }

    /// The duration rounded to the nearest whole number of `step`s, with
    /// halves rounding up. A zero step leaves it as it is.
    ///
    /// ```
    /// use hourline_core::Duration;
    ///
    /// let quarter = Duration::from_minutes(15);
    /// assert_eq!(Duration::from_minutes(22).round_nearest(quarter), Duration::from_minutes(15));
    /// assert_eq!(Duration::from_minutes(23).round_nearest(quarter), Duration::from_minutes(30));
    /// ```
    pub fn round_nearest(self, step: Duration) -> Duration {
        if step.is_zero() {
            return self;
        }
        let steps = (self.minutes * 2 + step.minutes) / (step.minutes * 2);
        Duration::from_minutes(steps * step.minutes)
    }

    /// The duration as decimal hours to two places, for invoices and
    /// spreadsheets: 1h 20m is `1.33`.
    pub fn decimal(self) -> DecimalHours {
        DecimalHours(self)
    }
}

impl Add for Duration {
    type Output = Duration;

    fn add(self, other: Duration) -> Duration {
        Duration::from_minutes(self.minutes + other.minutes)
    }
}

impl AddAssign for Duration {
    fn add_assign(&mut self, other: Duration) {
        self.minutes += other.minutes;
    }
}

impl Sum for Duration {
    fn sum<I: Iterator<Item = Duration>>(durations: I) -> Duration {
        durations.fold(Duration::ZERO, Add::add)
    }
}

impl<'a> Sum<&'a Duration> for Duration {
    fn sum<I: Iterator<Item = &'a Duration>>(durations: I) -> Duration {
        durations.copied().sum()
    }
}

impl fmt::Display for Duration {
    /// Writes `45m` under an hour, and `1h 05m` from an hour up.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self.hours_and_minutes() {
            (0, minutes) => format!("{minutes}m"),
            (hours, minutes) => format!("{hours}h {minutes:02}m"),
        };
        // Through `pad`, so that widths and alignment work in tables.
        f.pad(&text)
    }
}

impl FromStr for Duration {
    type Err = ErrorKind;

    /// Reads `1h30m`, `1h`, `90m`, `1:30` or `1.5h`.
    fn from_str(text: &str) -> Result<Duration, ErrorKind> {
        let invalid = || ErrorKind::InvalidDuration(text.to_string());
        let minutes = if let Some((hours, minutes)) = text.split_once(':') {
            clock_form(hours, minutes)
        } else if let Some(hours) = text.strip_suffix('h').filter(|hours| hours.contains('.')) {
            decimal_form(hours)
        } else {
            unit_form(text)
        };
        minutes.map(Duration::from_minutes).ok_or_else(invalid)
    }
}

/// Minutes in `H:MM`, given the text either side of the colon.
fn clock_form(hours: &str, minutes: &str) -> Option<u32> {
    if minutes.len() != 2 {
        return None;
    }
    let minutes = read_digits(minutes).filter(|&minutes| minutes < 60)?;
    read_digits(hours)?.checked_mul(60)?.checked_add(minutes)
}

/// Minutes in decimal hours such as `1.5` or `0.25`, rounded to the nearest
/// minute. At most two decimal places.
fn decimal_form(hours: &str) -> Option<u32> {
    let (whole, fraction) = hours.split_once('.')?;
    if fraction.is_empty() || fraction.len() > 2 {
        return None;
    }
    let whole = if whole.is_empty() {
        0
    } else {
        read_digits(whole)?
    };
    let scale = 10_u32.pow(fraction.len() as u32);
    let fraction = read_digits(fraction)?;
    let fraction_minutes = (fraction * 60 * 2 + scale) / (scale * 2);
    whole.checked_mul(60)?.checked_add(fraction_minutes)
}

/// Minutes in `1h30m`, `1h` or `90m`. With hours given, the minutes must be
/// under 60.
fn unit_form(text: &str) -> Option<u32> {
    let (hours, rest) = match text.split_once('h') {
        Some((hours, rest)) => (Some(read_digits(hours)?), rest),
        None => (None, text),
    };
    let minutes = match rest.strip_suffix('m') {
        Some(minutes) => Some(read_digits(minutes)?),
        None if rest.is_empty() => None,
        None => return None,
    };
    match (hours, minutes) {
        (None, None) => None,
        (Some(hours), None) => hours.checked_mul(60),
        (None, Some(minutes)) => Some(minutes),
        (Some(hours), Some(minutes)) if minutes < 60 => hours.checked_mul(60)?.checked_add(minutes),
        (Some(_), Some(_)) => None,
    }
}

/// A [`Duration`] written as decimal hours to two places, such as `1.33`.
/// Made by [`Duration::decimal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecimalHours(Duration);

impl fmt::Display for DecimalHours {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hundredths = (u64::from(self.0.minutes) * 100 + 30) / 60;
        let text = format!("{}.{:02}", hundredths / 100, hundredths % 100);
        f.pad(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minutes(text: &str) -> u32 {
        text.parse::<Duration>().unwrap().minutes()
    }

    #[test]
    fn reads_every_form_the_readme_lists() {
        assert_eq!(minutes("1h30m"), 90);
        assert_eq!(minutes("2h"), 120);
        assert_eq!(minutes("45m"), 45);
        assert_eq!(minutes("90m"), 90);
        assert_eq!(minutes("1:30"), 90);
        assert_eq!(minutes("1.5h"), 90);
        assert_eq!(minutes("0.25h"), 15);
        assert_eq!(minutes(".75h"), 45);
        assert_eq!(minutes("1.33h"), 80);
    }

    #[test]
    fn refuses_what_is_not_a_duration() {
        for text in [
            "", "h", "m", "1h90m", "1.h", "1.125h", "1:5", "1:60", "90", "1m30h", "-5m",
        ] {
            assert_eq!(
                text.parse::<Duration>(),
                Err(ErrorKind::InvalidDuration(text.to_string())),
                "{text}"
            );
        }
    }

    #[test]
    fn writes_minutes_alone_under_an_hour() {
        assert_eq!(Duration::ZERO.to_string(), "0m");
        assert_eq!(Duration::from_minutes(59).to_string(), "59m");
        assert_eq!(Duration::from_minutes(60).to_string(), "1h 00m");
        assert_eq!(format!("{:>8}", Duration::from_minutes(61)), "  1h 01m");
    }

    #[test]
    fn writes_decimal_hours_to_two_places() {
        assert_eq!(Duration::from_minutes(80).decimal().to_string(), "1.33");
        assert_eq!(Duration::from_minutes(59).decimal().to_string(), "0.98");
        assert_eq!(Duration::ZERO.decimal().to_string(), "0.00");
    }

    #[test]
    fn rounds_with_a_step() {
        let six = Duration::from_minutes(6);
        assert_eq!(Duration::from_minutes(7).round_up(six).minutes(), 12);
        assert_eq!(Duration::from_minutes(9).round_nearest(six).minutes(), 12);
        assert_eq!(Duration::from_minutes(8).round_nearest(six).minutes(), 6);
        assert_eq!(
            Duration::from_minutes(7).round_up(Duration::ZERO).minutes(),
            7
        );
    }

    #[test]
    fn adds_up() {
        let total: Duration = [30, 45, 15].map(Duration::from_minutes).iter().sum();
        assert_eq!(total, Duration::from_hours(1) + Duration::from_minutes(30));
    }

    #[test]
    fn builds_from_hours_and_minutes() {
        assert_eq!(
            Duration::from_hours_and_minutes(1, 30),
            Duration::from_minutes(90)
        );
        assert_eq!(
            Duration::from_hours_and_minutes(2, 75).to_string(),
            "3h 15m"
        );
    }
}
