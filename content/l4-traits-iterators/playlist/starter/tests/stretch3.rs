use l4_playlist::{Alternate, Playlist, Track};

fn playlist(name: &str, titles: &[&str]) -> Playlist {
    let mut playlist = Playlist::new(name);
    for title in titles {
        playlist.add(Track::new(title, name, 180));
    }
    playlist
}

#[test]
fn takes_turns_starting_with_the_first() {
    let mixed: Vec<u32> = Alternate::new([1, 3, 5].into_iter(), [2, 4, 6].into_iter()).collect();
    assert_eq!(mixed, [1, 2, 3, 4, 5, 6]);
}

#[test]
fn when_the_first_runs_out_the_rest_of_the_second_follows() {
    let mixed: Vec<char> = Alternate::new("ab".chars(), "WXYZ".chars()).collect();
    assert_eq!(mixed, ['a', 'W', 'b', 'X', 'Y', 'Z']);
}

#[test]
fn when_the_second_runs_out_the_rest_of_the_first_follows() {
    let mixed: Vec<char> = Alternate::new("abcd".chars(), "W".chars()).collect();
    assert_eq!(mixed, ['a', 'W', 'b', 'c', 'd']);
}

#[test]
fn two_empty_iterators_alternate_to_nothing() {
    let mut mixed = Alternate::new("".chars(), "".chars());
    assert_eq!(mixed.next(), None);
    assert_eq!(mixed.next(), None);
}

#[test]
fn it_is_lazy_so_endless_iterators_are_fine() {
    let evens = (0..).step_by(2);
    let odds = (1..).step_by(2);
    let first_five: Vec<u32> = Alternate::new(evens, odds).take(5).collect();
    assert_eq!(first_five, [0, 1, 2, 3, 4]);
}

#[test]
fn alternates_the_tracks_of_two_playlists() {
    let yours = playlist("Yours", &["Y1", "Y2", "Y3"]);
    let mine = playlist("Mine", &["M1"]);
    let titles: Vec<&str> = Alternate::new(yours.tracks(), mine.tracks())
        .map(|t| t.title.as_str())
        .collect();
    assert_eq!(titles, ["Y1", "M1", "Y2", "Y3"]);
}

#[test]
fn works_with_every_other_iterator_adapter() {
    let total: u32 = Alternate::new(1..=3, 10..=12).filter(|n| n % 2 == 0).sum();
    assert_eq!(total, 2 + 10 + 12);
}
