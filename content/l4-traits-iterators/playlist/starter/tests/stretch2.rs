use l4_playlist::{Playlist, Track};

fn road_trip() -> Playlist {
    let mut playlist = Playlist::new("Road trip");
    playlist.add(Track::new("Low Tide", "The Estuaries", 215));
    playlist.add(Track::new("Kettle On", "Mo Finch", 187));
    playlist.add(Track::new("Paper Boats", "Ines Okoro", 241));
    playlist.add(Track::new("Salt Marsh", "The Estuaries", 302));
    playlist
}

#[test]
fn tracks_yields_every_track_in_order() {
    let playlist = road_trip();
    let titles: Vec<&str> = playlist.tracks().map(|t| t.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Low Tide", "Kettle On", "Paper Boats", "Salt Marsh"]
    );
}

#[test]
fn tracks_can_be_chained_with_more_adapters() {
    let playlist = road_trip();
    let shortest = playlist.tracks().map(|t| t.seconds).min();
    assert_eq!(shortest, Some(187));
    assert_eq!(playlist.tracks().skip(1).step_by(2).count(), 2);
}

#[test]
fn longer_than_keeps_only_the_long_tracks() {
    let playlist = road_trip();
    let long: Vec<&Track> = playlist.longer_than(240).collect();
    assert_eq!(long.len(), 2);
    assert_eq!(long[0].title, "Paper Boats");
    assert_eq!(long[1].title, "Salt Marsh");
    assert_eq!(playlist.longer_than(302).count(), 0);
}

#[test]
fn count_where_asks_the_closure_about_each_track() {
    let playlist = road_trip();
    assert_eq!(playlist.count_where(|t| t.artist == "The Estuaries"), 2);
    let wanted = String::from("Mo Finch");
    assert_eq!(playlist.count_where(|t| t.artist == wanted), 1);
    assert_eq!(playlist.count_where(|_| false), 0);
}

#[test]
fn fits_in_takes_tracks_from_the_start_until_the_time_runs_out() {
    let playlist = road_trip();
    let fits = playlist.fits_in(450);
    assert_eq!(fits.len(), 2);
    assert_eq!(fits[1].title, "Kettle On");
    // Exactly enough time for the first two.
    assert_eq!(playlist.fits_in(402).len(), 2);
    assert_eq!(playlist.fits_in(401).len(), 1);
}

#[test]
fn fits_in_stops_at_the_first_track_that_does_not_fit() {
    let mut playlist = Playlist::new("Long then short");
    playlist.add(Track::new("Epic", "Mo Finch", 600));
    playlist.add(Track::new("Jingle", "Mo Finch", 10));
    // The jingle would fit, but it comes after a track that doesn't.
    assert!(playlist.fits_in(60).is_empty());
    assert_eq!(playlist.fits_in(10_000).len(), 2);
}

#[test]
fn numbered_lists_each_track_counting_from_one() {
    let playlist = road_trip();
    let lines = playlist.numbered();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0], "1. The Estuaries - Low Tide (3:35)");
    assert_eq!(lines[3], "4. The Estuaries - Salt Marsh (5:02)");
    assert!(Playlist::new("Empty").numbered().is_empty());
}
