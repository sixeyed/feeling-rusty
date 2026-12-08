//! A station's departure timetable, read from one block of text. Every
//! record borrows its fields from that text instead of copying them, and a
//! station name is only copied when it has to be tidied.
//!
//! The first line of a timetable names the station. Every other line is a
//! departure, four fields separated by `|`:
//!
//! ```text
//! 07:15 | Millbrook Parkway | 2 | Ashby Road, Coldwater
//! ```
//!
//! The time, the destination, the platform, and the stations the train calls
//! at on the way, separated by commas.

use std::borrow::Cow;

/// One train leaving the station. Every field is a slice of the line it was
/// read from, so a `Departure<'a>` can't outlive that text.
#[derive(Debug, Clone, PartialEq)]
pub struct Departure<'a> {
    pub time: &'a str,
    pub destination: &'a str,
    pub platform: &'a str,
    pub calling_points: &'a str,
}

/// A station's whole timetable, borrowed from the text it was read from.
#[derive(Debug, Clone, PartialEq)]
pub struct Timetable<'a> {
    pub station: &'a str,
    pub departures: Vec<Departure<'a>>,
}

/// Reads one departure line: exactly four fields separated by `|`, each with
/// the spaces around it trimmed. The time, destination and platform can't be
/// empty; the calling points can, for a train that runs non-stop.
pub fn parse_departure<'a>(line: &'a str) -> Option<Departure<'a>> {
    let mut fields = line.split('|').map(str::trim);
    let time = fields.next()?;
    let destination = fields.next()?;
    let platform = fields.next()?;
    let calling_points = fields.next()?;
    if fields.next().is_some() || time.is_empty() || destination.is_empty() || platform.is_empty() {
        return None;
    }
    Some(Departure {
        time,
        destination,
        platform,
        calling_points,
    })
}

impl<'a> Departure<'a> {
    /// Every station the train stops at, in order, ending at its destination.
    pub fn stops(&self) -> Vec<&'a str> {
        let mut stops: Vec<&'a str> = self
            .calling_points
            .split(',')
            .map(str::trim)
            .filter(|stop| !stop.is_empty())
            .collect();
        stops.push(self.destination);
        stops
    }

    /// The first station the train stops at: its first calling point, or its
    /// destination if it runs non-stop.
    pub fn next_stop(&self) -> &'a str {
        self.calling_points
            .split(',')
            .map(str::trim)
            .find(|stop| !stop.is_empty())
            .unwrap_or(self.destination)
    }

    /// Whether the train stops at `station`, on the way or at the end.
    pub fn calls_at(&self, station: &str) -> bool {
        self.stops().contains(&station)
    }
}

/// Reads a whole timetable: the station's name on the first line, then one
/// departure on each line after it. Blank lines are skipped. Text with no
/// station name, or with any line that isn't a departure, gives `None`.
pub fn parse_timetable<'a>(text: &'a str) -> Option<Timetable<'a>> {
    let mut lines = text.lines();
    let station = lines.next()?.trim();
    if station.is_empty() {
        return None;
    }
    let departures = lines
        .filter(|line| !line.trim().is_empty())
        .map(parse_departure)
        .collect::<Option<Vec<_>>>()?;
    Some(Timetable {
        station,
        departures,
    })
}

impl<'a> Timetable<'a> {
    /// The departures that stop at `station`, in timetable order.
    pub fn trains_to(&self, station: &str) -> Vec<&Departure<'a>> {
        self.departures
            .iter()
            .filter(|departure| departure.calls_at(station))
            .collect()
    }

    /// Every departure's destination, tidied, in timetable order.
    pub fn destinations(&self) -> Vec<Cow<'a, str>> {
        self.departures
            .iter()
            .map(|departure| tidy_name(departure.destination))
            .collect()
    }
}

/// A station name with the spaces at either end trimmed and every run of
/// spaces inside it made one. A name that only needed trimming is still
/// borrowed: a trimmed name is a slice of the original. Only a name with
/// spaces to collapse is copied.
pub fn tidy_name<'a>(name: &'a str) -> Cow<'a, str> {
    let trimmed = name.trim();
    if !trimmed.contains("  ") {
        return Cow::Borrowed(trimmed);
    }
    let words: Vec<&str> = trimmed.split(' ').filter(|word| !word.is_empty()).collect();
    Cow::Owned(words.join(" "))
}
