use std::fmt;

use l4_museum_labels::{Case, Coin, Exhibit};

/// A type the library has never seen, which can be displayed.
struct Fossil(u32);

impl fmt::Display for Fossil {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "fossil ({} million years)", self.0)
    }
}

/// A type that can't be displayed at all.
struct PackingCrate;

fn navigation() -> Case<Exhibit> {
    let mut case = Case::new("Navigation");
    case.add(Exhibit::new("Brass sextant", 1790));
    case.add(Exhibit::new("Ship's compass", 1820));
    case
}

#[test]
fn an_exhibit_displays_as_its_name_and_year() {
    assert_eq!(
        Exhibit::new("Brass sextant", 1790).to_string(),
        "Brass sextant (1790)"
    );
}

#[test]
fn a_case_counts_its_items_whatever_they_are() {
    let mut store: Case<PackingCrate> = Case::new("Store room");
    assert_eq!(store.count(), 0);
    store.add(PackingCrate);
    store.add(PackingCrate);
    assert_eq!(store.count(), 2);
}

#[test]
fn labels_are_each_items_text_in_order() {
    assert_eq!(
        navigation().labels(),
        vec!["Brass sextant (1790)", "Ship's compass (1820)"]
    );
    let empty: Case<Exhibit> = Case::new("Empty");
    assert!(empty.labels().is_empty());
}

#[test]
fn a_case_displays_as_its_title_and_its_items() {
    assert_eq!(
        navigation().to_string(),
        "Navigation [Brass sextant (1790); Ship's compass (1820)]"
    );
    let empty: Case<Exhibit> = Case::new("Empty");
    assert_eq!(format!("{empty}"), "Empty []");
}

#[test]
fn coins_display_and_label_like_exhibits() {
    let coin = Coin {
        pence: 2,
        year: 1797,
    };
    assert_eq!(coin.to_string(), "2p coin (1797)");
    let mut tray = Case::new("Coin tray");
    tray.add(coin);
    tray.add(Coin {
        pence: 1,
        year: 1860,
    });
    assert_eq!(tray.labels(), vec!["2p coin (1797)", "1p coin (1860)"]);
    assert_eq!(
        tray.to_string(),
        "Coin tray [2p coin (1797); 1p coin (1860)]"
    );
}

#[test]
fn a_case_of_a_type_from_the_tests_has_labels_too() {
    let mut rocks = Case::new("Rocks");
    rocks.add(Fossil(400));
    rocks.add(Fossil(65));
    assert_eq!(
        rocks.labels(),
        vec!["fossil (400 million years)", "fossil (65 million years)"]
    );
    assert_eq!(
        format!("{rocks}"),
        "Rocks [fossil (400 million years); fossil (65 million years)]"
    );
}

#[test]
fn a_case_of_cases_displays_each_case_inside_it() {
    let mut clocks = Case::new("Clocks");
    clocks.add(Exhibit::new("Carriage clock", 1880));
    let mut room: Case<Case<Exhibit>> = Case::new("Room 3");
    room.add(navigation());
    room.add(clocks);
    assert_eq!(
        room.to_string(),
        "Room 3 [Navigation [Brass sextant (1790); Ship's compass (1820)]; \
         Clocks [Carriage clock (1880)]]"
    );
    assert_eq!(room.labels()[1], "Clocks [Carriage clock (1880)]");
}
