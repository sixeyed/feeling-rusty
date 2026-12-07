use l4_playlist::{ParseTrackError, Playlist, Timed, Track};

#[test]
fn a_tuple_converts_into_a_track() {
    let track: Track = ("Low Tide", "The Estuaries", 215).into();
    assert_eq!(track, Track::new("Low Tide", "The Estuaries", 215));
    assert_eq!(
        Track::from(("Kettle On", "Mo Finch", 187)),
        Track::new("Kettle On", "Mo Finch", 187)
    );
}

#[test]
fn a_line_of_text_parses_into_a_track() {
    let track: Track = "Low Tide; The Estuaries; 3:35".parse().unwrap();
    assert_eq!(track, Track::new("Low Tide", "The Estuaries", 215));
}

#[test]
fn spaces_around_fields_are_trimmed() {
    let parsed = "  Kettle On ;Mo Finch;  0:07 ".parse::<Track>();
    assert_eq!(parsed, Ok(Track::new("Kettle On", "Mo Finch", 7)));
}

#[test]
fn too_few_or_too_many_fields_is_an_error() {
    assert_eq!(
        "Low Tide; 3:35".parse::<Track>(),
        Err(ParseTrackError::WrongFieldCount)
    );
    assert_eq!(
        "Low Tide; The Estuaries; 3:35; live".parse::<Track>(),
        Err(ParseTrackError::WrongFieldCount)
    );
    assert_eq!("".parse::<Track>(), Err(ParseTrackError::WrongFieldCount));
}

#[test]
fn a_malformed_duration_is_an_error() {
    for line in [
        "a; b; 215",
        "a; b; three:35",
        "a; b; 3:xx",
        "a; b; 3:75",
        "a; b; -1:30",
    ] {
        assert_eq!(
            line.parse::<Track>(),
            Err(ParseTrackError::BadDuration),
            "line: {line:?}"
        );
    }
}

#[test]
fn add_accepts_anything_that_converts_into_a_track() {
    let mut playlist = Playlist::new("Mixed sources");
    playlist.add(Track::new("Low Tide", "The Estuaries", 215));
    playlist.add(("Kettle On", "Mo Finch", 187));
    playlist.add("Paper Boats; Ines Okoro; 4:01".parse::<Track>().unwrap());
    assert_eq!(playlist.len(), 3);
    assert_eq!(playlist.seconds(), 215 + 187 + 241);
}

#[test]
fn import_reads_one_track_per_line_skipping_blank_ones() {
    let text = "Low Tide; The Estuaries; 3:35\n\n   \nKettle On; Mo Finch; 3:07\n";
    let playlist = Playlist::import("Road trip", text).unwrap();
    assert_eq!(playlist.name(), "Road trip");
    assert_eq!(playlist.len(), 2);
    assert_eq!(playlist.seconds(), 215 + 187);
}

#[test]
fn import_stops_at_the_first_bad_line() {
    let wrong_count_first = "Low Tide; 3:35\nKettle On; Mo Finch; 3:75";
    assert_eq!(
        Playlist::import("Broken", wrong_count_first).unwrap_err(),
        ParseTrackError::WrongFieldCount
    );
    let bad_duration_first = "Low Tide; The Estuaries; 3:35\nKettle On; Mo Finch; 3:75\na; b";
    assert_eq!(
        Playlist::import("Broken", bad_duration_first).unwrap_err(),
        ParseTrackError::BadDuration
    );
}

#[test]
fn importing_nothing_gives_an_empty_playlist() {
    let playlist = Playlist::import("Empty", "").unwrap();
    assert_eq!(playlist.name(), "Empty");
    assert!(playlist.is_empty());
}
