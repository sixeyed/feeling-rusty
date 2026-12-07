use l5_band_practice::{Band, Member, SetList};
use std::cell::RefCell;
use std::rc::Rc;

fn the_band() -> Band {
    Band::new(SetList::new(&[
        "Tin Roof Rain",
        "Slow Ferry",
        "Copper Wire",
    ]))
}

/// The set list `member` reads: one list, shared and changeable.
fn shared(member: &Member) -> &Rc<RefCell<SetList>> {
    member.set_list()
}

#[test]
fn a_song_one_member_adds_is_on_everyones_list() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    ana.add_song("Last Bus Home");
    let expected = [
        "Tin Roof Rain",
        "Slow Ferry",
        "Copper Wire",
        "Last Bus Home",
    ];
    assert_eq!(ana.titles(), expected);
    assert_eq!(ben.titles(), expected);
    assert!(ben.knows("Last Bus Home"));
}

#[test]
fn a_new_opener_is_everyones_opener() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    let cara = band.join("Cara", "drums");
    assert!(cara.open_with("Copper Wire"));
    let expected = ["Copper Wire", "Tin Roof Rain", "Slow Ferry"];
    assert_eq!(ana.titles(), expected);
    assert_eq!(ben.titles(), expected);
    assert_eq!(cara.titles(), expected);
}

#[test]
fn opening_with_a_song_not_on_the_list_changes_nothing() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    assert!(!ben.open_with("Last Bus Home"));
    assert_eq!(ana.titles(), ["Tin Roof Rain", "Slow Ferry", "Copper Wire"]);
}

#[test]
fn a_member_who_joins_later_sees_the_changes() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    ana.add_song("Last Bus Home");
    ana.open_with("Slow Ferry");
    let dev = band.join("Dev", "guitar");
    assert_eq!(
        dev.titles(),
        [
            "Slow Ferry",
            "Tin Roof Rain",
            "Copper Wire",
            "Last Bus Home"
        ]
    );
}

#[test]
fn changes_go_to_the_one_shared_list() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    ben.add_song("Last Bus Home");
    assert!(Rc::ptr_eq(shared(&ana), shared(&ben)));
    assert_eq!(Rc::strong_count(shared(&ana)), 3);
    assert_eq!(shared(&ana).borrow().songs().len(), 4);
}
