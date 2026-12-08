//! A station's departure timetable, read from one block of text. Every
//! record borrows its fields from that text instead of copying them.
//!
//! A departure is one line of four fields separated by `|`:
//!
//! ```text
//! 07:15 | Millbrook Parkway | 2 | Ashby Road, Coldwater
//! ```
//!
//! The time, the destination, the platform, and the stations the train calls
//! at on the way, separated by commas.

/// One train leaving the station. Every field is a slice of the line it was
/// read from, so a `Departure<'a>` can't outlive that text.
#[derive(Debug, Clone, PartialEq)]
pub struct Departure<'a> {
    pub time: &'a str,
    pub destination: &'a str,
    pub platform: &'a str,
    pub calling_points: &'a str,
}

/// Reads one departure line: exactly four fields separated by `|`, each with
/// the spaces around it trimmed. The time, destination and platform can't be
/// empty; the calling points can, for a train that runs non-stop.
pub fn parse_departure<'a>(line: &'a str) -> Option<Departure<'a>> {
    todo!("split {line:?} into its four fields")
}
