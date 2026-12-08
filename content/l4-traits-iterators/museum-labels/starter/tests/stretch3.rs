use std::fmt;

use l4_museum_labels::stretch1::{Label, Specimen};
use l4_museum_labels::stretch2::Gallery;
use l4_museum_labels::stretch3::Notice;
use l4_museum_labels::{Case, Coin, Exhibit};

/// A type the library has never seen, which can be displayed. It has no
/// `impl Label` of its own.
struct Fossil(u32);

impl fmt::Display for Fossil {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "fossil ({} million years)", self.0)
    }
}

/// Works for anything with a label, whatever its type.
fn printed<T: Label>(item: &T) -> String {
    item.label()
}

#[test]
fn a_type_from_the_tests_gets_a_label_from_its_display() {
    assert_eq!(Fossil(400).label(), "FOSSIL (400 MILLION YEARS)");
    assert_eq!(printed(&Fossil(65)), "FOSSIL (65 MILLION YEARS)");
}

#[test]
fn coins_and_galleries_get_labels_without_an_impl_of_their_own() {
    let coin = Coin {
        pence: 2,
        year: 1797,
    };
    assert_eq!(coin.label(), "2P COIN (1797)");
    let gallery = Gallery(vec![Exhibit::new("Carriage clock", 1880)]);
    assert_eq!(gallery.label(), "1 EXHIBIT\n- CARRIAGE CLOCK (1880)");
}

#[test]
fn numbers_and_text_get_labels_too() {
    assert_eq!(1851_u32.label(), "1851");
    assert_eq!(printed(&String::from("Way out")), "WAY OUT");
}

#[test]
fn a_case_of_anything_displayable_gets_a_label() {
    let mut rocks = Case::new("Rocks");
    rocks.add(Fossil(400));
    assert_eq!(rocks.label(), "ROCKS [FOSSIL (400 MILLION YEARS)]");
    let mut tray = Case::new("Coin tray");
    tray.add(Coin {
        pence: 1,
        year: 1860,
    });
    assert_eq!(printed(&tray), "COIN TRAY [1P COIN (1860)]");
}

#[test]
fn a_notice_gets_the_same_label_as_everything_else() {
    let notice = Notice::new("Gallery closed for cleaning");
    assert_eq!(notice.to_string(), "Gallery closed for cleaning");
    assert_eq!(notice.label(), "GALLERY CLOSED FOR CLEANING");
}

#[test]
fn the_earlier_labels_are_unchanged() {
    assert_eq!(
        Exhibit::new("Brass sextant", 1790).label(),
        "BRASS SEXTANT (1790)"
    );
    assert_eq!(
        Specimen::new("Ammonite", "Lyme Regis").label(),
        "AMMONITE, FOUND AT LYME REGIS"
    );
}
