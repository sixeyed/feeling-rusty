//! Rounding each entry's time before it is added up.

use std::fmt;

use hourline_core::Duration;

/// How each entry's time is rounded before a report adds it up.
///
/// Rounding is per entry, as most invoicing works: two 10-minute calls
/// rounded up to the quarter hour are 30 minutes, not 15.
///
/// ```
/// use hourline_core::Duration;
/// use hourline_report::Rounding;
///
/// let quarter = Duration::from_minutes(15);
/// assert_eq!(Rounding::Up(quarter).apply(Duration::from_minutes(10)), quarter);
/// assert_eq!(Rounding::Nearest(quarter).apply(Duration::from_minutes(7)), Duration::ZERO);
/// assert_eq!(Rounding::Exact.apply(Duration::from_minutes(7)), Duration::from_minutes(7));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Rounding {
    /// Times are added up as they were written. The default.
    #[default]
    Exact,
    /// Each entry is rounded to the nearest multiple of the step, halves up.
    Nearest(Duration),
    /// Each entry is rounded up to a multiple of the step.
    Up(Duration),
}

impl Rounding {
    /// `duration`, rounded.
    pub fn apply(self, duration: Duration) -> Duration {
        match self {
            Rounding::Exact => duration,
            Rounding::Nearest(step) => duration.round_nearest(step),
            Rounding::Up(step) => duration.round_up(step),
        }
    }
}

impl fmt::Display for Rounding {
    /// Says what the rounding does, for the foot of a report.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Rounding::Exact => f.write_str("not rounded"),
            Rounding::Nearest(step) => write!(f, "each entry rounded to the nearest {step}"),
            Rounding::Up(step) => write!(f, "each entry rounded up to {step}"),
        }
    }
}
