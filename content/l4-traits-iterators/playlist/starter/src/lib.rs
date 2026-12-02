//! A small music playlist library.

use std::fmt;

/// Anything that lasts a known number of seconds.
pub trait Timed {
    /// Total running time in seconds.
    fn seconds(&self) -> u32;

    /// The running time as `minutes:seconds`, with the seconds always two
    /// digits: `3:05`, `0:42`, `61:00`.
    ///
    /// This is a default method: write it once here, in terms of
    /// `self.seconds()`, and every implementor gets it for free.
    fn formatted(&self) -> String {
        todo!()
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
        todo!()
    }
}

impl Timed for Track {
    fn seconds(&self) -> u32 {
        todo!()
    }
}

impl fmt::Display for Track {
    /// Writes the track as `Artist - Title (m:ss)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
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
        todo!()
    }

    /// The playlist's name.
    pub fn name(&self) -> &str {
        todo!()
    }

    /// Adds a track to the end.
    pub fn add(&mut self, track: Track) {
        todo!()
    }

    /// How many tracks are in the playlist.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// True if there are no tracks.
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

impl Timed for Playlist {
    /// A playlist lasts as long as all its tracks together.
    fn seconds(&self) -> u32 {
        todo!()
    }
}
