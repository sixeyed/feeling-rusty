//! Calendar dates, with no time of day and no time zone.

use std::fmt;
use std::ops::RangeInclusive;
use std::str::FromStr;

use crate::error::ErrorKind;
use crate::parse::read_digits;

/// A day of the week.
///
/// Weeks run from Monday to Sunday, as in ISO 8601, so the days order that
/// way too: `Weekday::Monday < Weekday::Sunday`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    /// The first day of the week.
    Monday,
    /// The second day of the week.
    Tuesday,
    /// The third day of the week.
    Wednesday,
    /// The fourth day of the week.
    Thursday,
    /// The fifth day of the week.
    Friday,
    /// The sixth day of the week.
    Saturday,
    /// The seventh and last day of the week.
    Sunday,
}

impl Weekday {
    /// Every day of the week, Monday first.
    pub const ALL: [Weekday; 7] = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];

    /// Whether this is Saturday or Sunday.
    pub fn is_weekend(self) -> bool {
        matches!(self, Weekday::Saturday | Weekday::Sunday)
    }

    /// How many days this is after Monday: 0 for Monday, 6 for Sunday.
    pub fn days_from_monday(self) -> u8 {
        self as u8
    }

    /// The day's name in full, such as "Monday".
    pub fn name(self) -> &'static str {
        match self {
            Weekday::Monday => "Monday",
            Weekday::Tuesday => "Tuesday",
            Weekday::Wednesday => "Wednesday",
            Weekday::Thursday => "Thursday",
            Weekday::Friday => "Friday",
            Weekday::Saturday => "Saturday",
            Weekday::Sunday => "Sunday",
        }
    }

    /// The first three letters of the day's name, such as "Mon".
    pub fn short_name(self) -> &'static str {
        &self.name()[..3]
    }
}

impl fmt::Display for Weekday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Weekday {
    type Err = ErrorKind;

    /// Reads a day's full name or its first three letters, in any case:
    /// `Mon`, `monday` and `MONDAY` are all Monday.
    fn from_str(text: &str) -> Result<Weekday, ErrorKind> {
        Weekday::ALL
            .into_iter()
            .find(|day| {
                text.eq_ignore_ascii_case(day.name()) || text.eq_ignore_ascii_case(day.short_name())
            })
            .ok_or_else(|| ErrorKind::InvalidWeekday(text.to_string()))
    }
}

/// A calendar date, such as 2 November 2026.
///
/// Dates are written `YYYY-MM-DD` and order by time, earliest first. Years
/// run from 1 to 9999, in the Gregorian calendar.
///
/// ```
/// use hourline_core::{Date, Weekday};
///
/// let date: Date = "2026-11-02".parse()?;
/// assert_eq!(date.weekday(), Weekday::Monday);
/// assert_eq!(date.add_days(7).to_string(), "2026-11-09");
/// assert_eq!(date.long().to_string(), "Mon 2 Nov 2026");
/// # Ok::<(), hourline_core::ErrorKind>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

/// The years a [`Date`] can be in. Four digits are plenty for a timesheet.
const YEARS: RangeInclusive<i32> = 1..=9999;

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Days from 0000-03-01 to 1970-01-01, the day [`Date::days_since_epoch`]
/// counts from.
const EPOCH_OFFSET: i64 = 719_468;

/// Days in 400 years of the Gregorian calendar, after which it repeats.
const DAYS_PER_ERA: i64 = 146_097;

impl Date {
    /// The date with this year, month (1 to 12) and day of the month, or
    /// `None` if there is no such day, such as 30 February.
    pub fn new(year: i32, month: u8, day: u8) -> Option<Date> {
        let valid = YEARS.contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in_month(year, month)).contains(&day);
        valid.then_some(Date { year, month, day })
    }

    /// The year, such as 2026.
    pub fn year(self) -> i32 {
        self.year
    }

    /// The month, from 1 for January to 12 for December.
    pub fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, from 1.
    pub fn day(self) -> u8 {
        self.day
    }

    /// The month's name in full, such as "November".
    pub fn month_name(self) -> &'static str {
        MONTH_NAMES[usize::from(self.month - 1)]
    }

    /// How many days this date is after 1 January 1970, which is day 0.
    /// Earlier dates are negative.
    pub fn days_since_epoch(self) -> i64 {
        // Count years from March, so that a leap day falls at the end of one.
        let month = i64::from(self.month);
        let year = i64::from(self.year) - i64::from(month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year - era * 400;
        let month_from_march = (month + 9) % 12;
        let day_of_year = (153 * month_from_march + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * DAYS_PER_ERA + day_of_era - EPOCH_OFFSET
    }

    /// The date that many days after 1 January 1970, or `None` if it falls
    /// outside the years a `Date` can hold.
    pub fn from_days_since_epoch(days: i64) -> Option<Date> {
        let days = days.checked_add(EPOCH_OFFSET)?;
        let era = days.div_euclid(DAYS_PER_ERA);
        let day_of_era = days - era * DAYS_PER_ERA;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_from_march = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
        let month = if month_from_march < 10 {
            month_from_march + 3
        } else {
            month_from_march - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Date::new(
            i32::try_from(year).ok()?,
            u8::try_from(month).ok()?,
            u8::try_from(day).ok()?,
        )
    }

    /// The date `days` days later, or earlier for a negative number, or
    /// `None` if that falls outside the years a `Date` can hold.
    pub fn checked_add_days(self, days: i64) -> Option<Date> {
        Date::from_days_since_epoch(self.days_since_epoch().checked_add(days)?)
    }

    /// The date `days` days later, or earlier for a negative number.
    ///
    /// # Panics
    ///
    /// If the result is outside the years 1 to 9999. Use
    /// [`Date::checked_add_days`] where that could happen.
    pub fn add_days(self, days: i64) -> Date {
        self.checked_add_days(days)
            .expect("a date between the years 1 and 9999")
    }

    /// How many days `later` is after this date; negative if it is before.
    pub fn days_until(self, later: Date) -> i64 {
        later.days_since_epoch() - self.days_since_epoch()
    }

    /// The day of the week this date falls on.
    pub fn weekday(self) -> Weekday {
        // Day zero, 1970-01-01, was a Thursday: three days after a Monday.
        let from_monday = (self.days_since_epoch() + 3).rem_euclid(7);
        Weekday::ALL[from_monday as usize]
    }

    /// The Monday that starts this date's week.
    ///
    /// Weeks run from Monday to Sunday, as in ISO 8601, so a Monday is its
    /// own week start and a Sunday's is the Monday six days before it.
    pub fn week_start(self) -> Date {
        self.add_days(-i64::from(self.weekday().days_from_monday()))
    }

    /// Whether the date is a Saturday or a Sunday.
    pub fn is_weekend(self) -> bool {
        self.weekday().is_weekend()
    }

    /// The first day of this date's month.
    pub fn month_start(self) -> Date {
        Date { day: 1, ..self }
    }

    /// The last day of this date's month.
    pub fn month_end(self) -> Date {
        Date {
            day: days_in_month(self.year, self.month),
            ..self
        }
    }

    /// The date written out for people, such as "Mon 2 Nov 2026".
    pub fn long(self) -> LongDate {
        LongDate(self)
    }
}

/// Whether `year` has a 29 February.
fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// How many days `month` (1 to 12) has in `year`.
fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl fmt::Display for Date {
    /// Writes the date as `YYYY-MM-DD`, the form a timesheet uses.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = ErrorKind;

    /// Reads a date written `YYYY-MM-DD`, such as `2026-11-02`.
    fn from_str(text: &str) -> Result<Date, ErrorKind> {
        let invalid = || ErrorKind::InvalidDate(text.to_string());
        let bytes = text.as_bytes();
        if !text.is_ascii() || bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(invalid());
        }
        let year = read_digits(&text[..4]).ok_or_else(invalid)?;
        let month = read_digits(&text[5..7]).ok_or_else(invalid)?;
        let day = read_digits(&text[8..]).ok_or_else(invalid)?;
        // Four and two digits always fit.
        Date::new(year as i32, month as u8, day as u8)
            .ok_or_else(|| ErrorKind::NoSuchDate(text.to_string()))
    }
}

/// A [`Date`] written out for people: "Mon 2 Nov 2026". Made by
/// [`Date::long`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LongDate(Date);

impl fmt::Display for LongDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let date = self.0;
        write!(
            f,
            "{} {} {} {}",
            date.weekday().short_name(),
            date.day,
            &date.month_name()[..3],
            date.year
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Date {
        text.parse().unwrap()
    }

    #[test]
    fn reads_and_writes_the_timesheet_form() {
        assert_eq!(date("2026-11-02"), Date::new(2026, 11, 2).unwrap());
        assert_eq!(date("0001-01-01").to_string(), "0001-01-01");
        assert_eq!(date("2026-11-02").to_string(), "2026-11-02");
    }

    #[test]
    fn refuses_text_that_is_not_a_date() {
        for text in [
            "",
            "2026-1-02",
            "2026/11/02",
            "26-11-02",
            "2026-11-+2",
            "２026-11-02",
        ] {
            assert_eq!(
                text.parse::<Date>(),
                Err(ErrorKind::InvalidDate(text.to_string()))
            );
        }
    }

    #[test]
    fn refuses_days_that_are_not_in_the_calendar() {
        for text in [
            "2026-02-29",
            "2026-04-31",
            "2026-13-01",
            "2026-00-10",
            "0000-01-01",
        ] {
            assert_eq!(
                text.parse::<Date>(),
                Err(ErrorKind::NoSuchDate(text.to_string()))
            );
        }
        assert!(Date::new(2028, 2, 29).is_some());
        assert!(Date::new(2100, 2, 29).is_none());
        assert!(Date::new(2000, 2, 29).is_some());
    }

    #[test]
    fn counts_days_from_the_epoch_both_ways() {
        assert_eq!(date("1970-01-01").days_since_epoch(), 0);
        assert_eq!(date("1969-12-31").days_since_epoch(), -1);
        assert_eq!(date("2026-11-02").days_since_epoch(), 20_759);
        for days in -719_000..2_932_000 {
            if days % 997 == 0 {
                let date = Date::from_days_since_epoch(days).unwrap();
                assert_eq!(date.days_since_epoch(), days, "{date}");
            }
        }
    }

    #[test]
    fn adds_days_across_months_and_years() {
        assert_eq!(date("2026-12-31").add_days(1), date("2027-01-01"));
        assert_eq!(date("2028-03-01").add_days(-1), date("2028-02-29"));
        assert_eq!(date("2026-11-02").days_until(date("2026-12-25")), 53);
        assert_eq!(date("9999-12-31").checked_add_days(1), None);
    }

    #[test]
    fn knows_the_day_of_the_week() {
        assert_eq!(date("1970-01-01").weekday(), Weekday::Thursday);
        assert_eq!(date("2026-11-02").weekday(), Weekday::Monday);
        assert_eq!(date("2026-11-08").weekday(), Weekday::Sunday);
        assert_eq!(date("2000-02-29").weekday(), Weekday::Tuesday);
    }

    #[test]
    fn week_start_is_the_monday_on_or_before() {
        assert_eq!(date("2026-11-02").week_start(), date("2026-11-02"));
        assert_eq!(date("2026-11-04").week_start(), date("2026-11-02"));
        assert_eq!(date("2026-11-08").week_start(), date("2026-11-02"));
        assert_eq!(date("2026-11-01").week_start(), date("2026-10-26"));
    }

    #[test]
    fn week_start_is_never_after_the_date() {
        let first = date("2026-10-01");
        for offset in 0..60 {
            let day = first.add_days(offset);
            let start = day.week_start();
            assert!(start <= day && start.days_until(day) < 7, "{day}");
        }
    }

    #[test]
    fn dates_in_one_week_share_a_start() {
        let start = date("2026-11-04").week_start();
        for offset in 0..7 {
            assert_eq!(start.add_days(offset).week_start(), start);
        }
    }

    #[test]
    fn finds_the_ends_of_a_month() {
        assert_eq!(date("2028-02-10").month_end(), date("2028-02-29"));
        assert_eq!(date("2026-11-30").month_start(), date("2026-11-01"));
    }

    #[test]
    fn writes_dates_out_for_people() {
        assert_eq!(date("2026-11-02").long().to_string(), "Mon 2 Nov 2026");
        assert_eq!(date("2026-05-31").long().to_string(), "Sun 31 May 2026");
    }

    #[test]
    fn reads_weekday_names_in_either_length() {
        assert_eq!("mon".parse(), Ok(Weekday::Monday));
        assert_eq!("SUNDAY".parse(), Ok(Weekday::Sunday));
        assert!("Mo".parse::<Weekday>().is_err());
    }

    #[test]
    fn knows_the_weekend() {
        assert!(!date("2026-11-06").is_weekend());
        assert!(date("2026-11-07").is_weekend());
        assert!(date("2026-11-08").is_weekend());
        assert!(!date("2026-11-09").is_weekend());
    }
}
