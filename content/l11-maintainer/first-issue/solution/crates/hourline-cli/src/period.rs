//! The periods a report can be limited to, counted from today.

use hourline_core::{Date, DateRange};

/// The dates a report is limited to, as the command line gives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    /// `--this-week`: Monday to Sunday of the week today is in.
    ThisWeek,
    /// `--last-week`: the week before this one.
    LastWeek,
    /// `--this-month`: the calendar month today is in.
    ThisMonth,
    /// `--last-month`: the calendar month before this one.
    LastMonth,
    /// `--from` and `--to`, either of which may be left out.
    Between {
        /// The first date to include.
        from: Option<Date>,
        /// The last date to include.
        to: Option<Date>,
    },
}

impl Period {
    /// The first and last dates of the period, counting from `today`. Either
    /// end is `None` when the period leaves it open.
    pub fn bounds(self, today: Date) -> (Option<Date>, Option<Date>) {
        let range = match self {
            Period::ThisWeek => week_of(today),
            Period::LastWeek => week_of(today.add_days(-7)),
            Period::ThisMonth => DateRange::month_of(today),
            Period::LastMonth => DateRange::month_of(today.month_start().add_days(-1)),
            Period::Between { from, to } => return (from, to),
        };
        (Some(range.start()), Some(range.end()))
    }
}

/// The week `date` is in, Monday to Sunday.
fn week_of(date: Date) -> DateRange {
    let monday = date.week_start();
    DateRange::new(monday, monday.add_days(6)).expect("a week ends after it starts")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Date {
        text.parse().unwrap()
    }

    fn bounds(period: Period, today: &str) -> (String, String) {
        let (from, to) = period.bounds(date(today));
        (from.unwrap().to_string(), to.unwrap().to_string())
    }

    #[test]
    fn a_week_is_monday_to_sunday() {
        for today in ["2026-11-02", "2026-11-04", "2026-11-08"] {
            assert_eq!(
                bounds(Period::ThisWeek, today),
                ("2026-11-02".to_string(), "2026-11-08".to_string()),
                "{today}"
            );
        }
        assert_eq!(
            bounds(Period::LastWeek, "2026-11-08"),
            ("2026-10-26".to_string(), "2026-11-01".to_string())
        );
    }

    #[test]
    fn months_are_calendar_months() {
        assert_eq!(
            bounds(Period::ThisMonth, "2026-11-04"),
            ("2026-11-01".to_string(), "2026-11-30".to_string())
        );
        assert_eq!(
            bounds(Period::LastMonth, "2027-01-15"),
            ("2026-12-01".to_string(), "2026-12-31".to_string())
        );
    }

    #[test]
    fn from_and_to_are_given_as_they_are() {
        let period = Period::Between {
            from: Some(date("2026-11-02")),
            to: None,
        };
        assert_eq!(
            period.bounds(date("2030-01-01")),
            (Some(date("2026-11-02")), None)
        );
    }
}
