use l5_band_practice::{Band, SetList};
use std::rc::Rc;

fn the_band() -> Band {
    Band::new(SetList::new(&[
        "Tin Roof Rain",
        "Slow Ferry",
        "Copper Wire",
    ]))
}

#[test]
fn every_member_reads_the_bands_songs() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    assert_eq!(ana.name(), "Ana");
    assert_eq!(ben.instrument(), "bass");
    assert_eq!(ana.titles(), ["Tin Roof Rain", "Slow Ferry", "Copper Wire"]);
    assert_eq!(ben.titles(), ana.titles());
    assert!(ben.knows("Slow Ferry"));
    assert!(!ben.knows("Last Bus Home"));
}

#[test]
fn a_member_reads_the_bands_own_set_list() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    assert!(Rc::ptr_eq(band.set_list(), ana.set_list()));
}

#[test]
fn every_member_reads_the_same_set_list() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    let cara = band.join("Cara", "drums");
    assert!(Rc::ptr_eq(ana.set_list(), ben.set_list()));
    assert!(Rc::ptr_eq(ben.set_list(), cara.set_list()));
}

#[test]
fn the_count_goes_up_by_one_for_each_member() {
    let band = the_band();
    assert_eq!(Rc::strong_count(band.set_list()), 1);
    let _ana = band.join("Ana", "vocals");
    assert_eq!(Rc::strong_count(band.set_list()), 2);
    let _ben = band.join("Ben", "bass");
    let _cara = band.join("Cara", "drums");
    assert_eq!(Rc::strong_count(band.set_list()), 4);
}

#[test]
fn a_member_who_leaves_takes_one_off_the_count() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    drop(ben);
    assert_eq!(Rc::strong_count(band.set_list()), 2);
    assert_eq!(Rc::strong_count(ana.set_list()), 2);
}

#[test]
fn members_keep_the_set_list_after_the_band_is_gone() {
    let band = the_band();
    let ana = band.join("Ana", "vocals");
    let ben = band.join("Ben", "bass");
    drop(band);
    assert_eq!(Rc::strong_count(ana.set_list()), 2);
    assert!(Rc::ptr_eq(ana.set_list(), ben.set_list()));
    assert_eq!(ana.titles(), ["Tin Roof Rain", "Slow Ferry", "Copper Wire"]);
}
