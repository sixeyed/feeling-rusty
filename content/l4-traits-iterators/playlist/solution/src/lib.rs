//! A small music playlist library.

use std::fmt;
use std::str::FromStr;

/// Anything that lasts a known number of seconds.
pub trait Timed {
    /// Total running time in seconds.
    fn seconds(&self) -> u32;

    /// The running time as `minutes:seconds`, with the seconds always two
    /// digits: `3:05`, `0:42`, `61:00`.
    fn formatted(&self) -> String {
        let total = self.seconds();
        format!("{}:{:02}", total / 60, total % 60)
    }
}

/// One song.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub seconds: u32,
}

impl Track {
    /// Builds a track from borrowed text.
    pub fn new(title: &str, artist: &str, seconds: u32) -> Self {
        Track {
            title: title.to_string(),
            artist: artist.to_string(),
            seconds,
        }
    }
}

impl Timed for Track {
    fn seconds(&self) -> u32 {
        self.seconds
    }
}

impl fmt::Display for Track {
    /// Writes the track as `Artist - Title (m:ss)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - {} ({})", self.artist, self.title, self.formatted())
    }
}

impl From<(&str, &str, u32)> for Track {
    /// Converts a `(title, artist, seconds)` tuple.
    fn from((title, artist, seconds): (&str, &str, u32)) -> Self {
        Track::new(title, artist, seconds)
    }
}

/// Why a line of text couldn't be read as a track.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseTrackError {
    /// The line didn't have exactly three `;`-separated fields.
    WrongFieldCount,
    /// The third field wasn't a valid `m:ss` duration.
    BadDuration,
}

impl FromStr for Track {
    type Err = ParseTrackError;

    /// Parses `Title; Artist; m:ss`.
    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let fields: Vec<&str> = line.split(';').map(str::trim).collect();
        let [title, artist, duration] = fields[..] else {
            return Err(ParseTrackError::WrongFieldCount);
        };
        let (minutes, seconds) = duration
            .split_once(':')
            .ok_or(ParseTrackError::BadDuration)?;
        let minutes: u32 = minutes.parse().map_err(|_| ParseTrackError::BadDuration)?;
        let seconds: u32 = seconds.parse().map_err(|_| ParseTrackError::BadDuration)?;
        if seconds >= 60 {
            return Err(ParseTrackError::BadDuration);
        }
        Ok(Track::new(title, artist, minutes * 60 + seconds))
    }
}

/// A named, ordered list of tracks.
#[derive(Debug)]
pub struct Playlist {
    name: String,
    tracks: Vec<Track>,
}

impl Playlist {
    /// An empty playlist.
    pub fn new(name: &str) -> Self {
        Playlist {
            name: name.to_string(),
            tracks: Vec::new(),
        }
    }

    /// The playlist's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Adds a track, or anything that converts into one, to the end.
    pub fn add(&mut self, track: impl Into<Track>) {
        self.tracks.push(track.into());
    }

    /// Reads an import file with one `Title; Artist; m:ss` track per line,
    /// skipping blank lines. The first line that doesn't parse is the error.
    pub fn import(name: &str, text: &str) -> Result<Playlist, ParseTrackError> {
        let tracks = text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::parse)
            .collect::<Result<_, _>>()?;
        Ok(Playlist {
            name: name.to_string(),
            tracks,
        })
    }

    /// How many tracks are in the playlist.
    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    /// True if there are no tracks.
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    /// The tracks, in playing order.
    pub fn tracks(&self) -> impl Iterator<Item = &Track> + '_ {
        self.tracks.iter()
    }

    /// The tracks that run for more than `seconds`, in playing order.
    pub fn longer_than(&self, seconds: u32) -> impl Iterator<Item = &Track> + '_ {
        self.tracks.iter().filter(move |t| t.seconds > seconds)
    }

    /// How many tracks the predicate says yes to.
    pub fn count_where(&self, predicate: impl Fn(&Track) -> bool) -> usize {
        self.tracks.iter().filter(|t| predicate(t)).count()
    }

    /// The tracks from the start of the playlist that can be played, in
    /// order and in full, within `budget_seconds`.
    pub fn fits_in(&self, budget_seconds: u32) -> Vec<&Track> {
        let mut used = 0;
        self.tracks
            .iter()
            .take_while(|t| {
                used += t.seconds;
                used <= budget_seconds
            })
            .collect()
    }

    /// One line per track, numbered from 1: `1. Artist - Title (m:ss)`.
    pub fn numbered(&self) -> Vec<String> {
        (1..)
            .zip(&self.tracks)
            .map(|(number, track)| format!("{number}. {track}"))
            .collect()
    }
}

impl Timed for Playlist {
    /// A playlist lasts as long as all its tracks together.
    fn seconds(&self) -> u32 {
        self.tracks.iter().map(|t| t.seconds).sum()
    }
}

/// Takes turns between two iterators, starting with the first. When one runs
/// out, the rest of the other follows.
pub struct Alternate<A, B> {
    first: A,
    second: B,
    first_is_next: bool,
}

impl<A, B> Alternate<A, B> {
    /// Sets up the alternation; nothing is pulled from either side yet.
    pub fn new(first: A, second: B) -> Self {
        Alternate {
            first,
            second,
            first_is_next: true,
        }
    }
}

impl<A, B> Iterator for Alternate<A, B>
where
    A: Iterator,
    B: Iterator<Item = A::Item>,
{
    type Item = A::Item;

    fn next(&mut self) -> Option<Self::Item> {
        let from_first = self.first_is_next;
        self.first_is_next = !from_first;
        if from_first {
            self.first.next().or_else(|| self.second.next())
        } else {
            self.second.next().or_else(|| self.first.next())
        }
    }
}
