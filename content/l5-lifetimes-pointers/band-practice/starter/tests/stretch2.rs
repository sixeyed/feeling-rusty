use l5_band_practice::{Band, SetList};

fn the_band() -> Band {
    Band::new(SetList::new(&[
        "Tin Roof Rain",
        "Slow Ferry",
        "Copper Wire",
    ]))
}

#[test]
fn a_new_suggestion_goes_on_everyones_list() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    assert!(ben.suggest("Last Bus Home"));
    assert_eq!(
        ana.titles(),
        [
            "Tin Roof Rain",
            "Slow Ferry",
            "Copper Wire",
            "Last Bus Home"
        ]
    );
}

#[test]
fn a_song_already_on_the_list_is_not_suggested_twice() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    assert!(!ana.suggest("Slow Ferry"));
    assert_eq!(ben.titles(), ["Tin Roof Rain", "Slow Ferry", "Copper Wire"]);
}

#[test]
fn an_encore_plays_the_opener_again_at_the_end() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    assert_eq!(ana.encore(), Some(String::from("Tin Roof Rain")));
    assert_eq!(
        ben.titles(),
        [
            "Tin Roof Rain",
            "Slow Ferry",
            "Copper Wire",
            "Tin Roof Rain"
        ]
    );
}

#[test]
fn an_empty_set_list_has_no_encore() {
    let band = Band::new(SetList::new(&[]));
    let ana = band.join("Ana", "vocals");
    assert_eq!(ana.encore(), None);
    assert!(ana.titles().is_empty());
}

#[test]
fn the_list_can_still_be_changed_after_a_suggestion_and_an_encore() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    ana.suggest("Last Bus Home");
    ana.encore();
    ben.open_with("Copper Wire");
    assert_eq!(
        ana.titles(),
        [
            "Copper Wire",
            "Tin Roof Rain",
            "Slow Ferry",
            "Last Bus Home",
            "Tin Roof Rain"
        ]
    );
}
