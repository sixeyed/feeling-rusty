use l4_playlist::{Playlist, Timed, Track};

/// A type the library has never heard of. It only says how long it lasts,
/// so `formatted` has to come from the trait's default method.
struct Advert {
    length: u32,
}

impl Timed for Advert {
    fn seconds(&self) -> u32 {
        self.length
    }
}

#[test]
fn new_track_keeps_its_title_artist_and_length() {
    let track = Track::new("Low Tide", "The Estuaries", 215);
    assert_eq!(track.title, "Low Tide");
    assert_eq!(track.artist, "The Estuaries");
    assert_eq!(track.seconds(), 215);
}

#[test]
fn formatted_time_is_minutes_and_two_digit_seconds() {
    assert_eq!(Track::new("a", "b", 215).formatted(), "3:35");
    assert_eq!(Track::new("a", "b", 185).formatted(), "3:05");
    assert_eq!(Track::new("a", "b", 42).formatted(), "0:42");
    assert_eq!(Track::new("a", "b", 3660).formatted(), "61:00");
}

#[test]
fn any_timed_type_gets_formatted_for_free() {
    let advert = Advert { length: 30 };
    assert_eq!(advert.formatted(), "0:30");
}

#[test]
fn track_displays_as_artist_title_and_time() {
    let track = Track::new("Low Tide", "The Estuaries", 215);
    assert_eq!(track.to_string(), "The Estuaries - Low Tide (3:35)");
    assert_eq!(
        format!("Now playing: {track}"),
        "Now playing: The Estuaries - Low Tide (3:35)"
    );
}

#[test]
fn a_new_playlist_is_empty_and_has_a_name() {
    let playlist = Playlist::new("Road trip");
    assert_eq!(playlist.name(), "Road trip");
    assert!(playlist.is_empty());
    assert_eq!(playlist.len(), 0);
    assert_eq!(playlist.seconds(), 0);
}

#[test]
fn a_playlist_lasts_as_long_as_its_tracks() {
    let mut playlist = Playlist::new("Road trip");
    playlist.add(Track::new("Low Tide", "The Estuaries", 215));
    playlist.add(Track::new("Kettle On", "Mo Finch", 187));
    assert_eq!(playlist.len(), 2);
    assert!(!playlist.is_empty());
    assert_eq!(playlist.seconds(), 402);
    assert_eq!(playlist.formatted(), "6:42");
}
