use std::fmt;

use l4_museum_labels::stretch1::Label;
use l4_museum_labels::stretch2::Gallery;
use l4_museum_labels::Exhibit;

/// Works for anything that can be displayed, whatever its type.
fn shown<T: fmt::Display>(item: &T) -> String {
    format!("{item}")
}

/// Works for anything with a label, whatever its type.
fn printed<T: Label>(item: &T) -> String {
    item.label()
}

fn maritime() -> Gallery {
    Gallery(vec![
        Exhibit::new("Brass sextant", 1790),
        Exhibit::new("Ship's compass", 1820),
        Exhibit::new("Carriage clock", 1880),
    ])
}

#[test]
fn a_gallery_wraps_a_vec_of_exhibits() {
    let gallery = maritime();
    assert_eq!(gallery.0.len(), 3);
    assert_eq!(gallery.0[0], Exhibit::new("Brass sextant", 1790));
}

#[test]
fn a_gallery_displays_as_a_guide_one_exhibit_to_a_line() {
    assert_eq!(
        maritime().to_string(),
        "3 exhibits\n\
         - Brass sextant (1790)\n\
         - Ship's compass (1820)\n\
         - Carriage clock (1880)"
    );
}

#[test]
fn a_gallery_of_one_says_exhibit_and_an_empty_one_says_none_follow() {
    let one = Gallery(vec![Exhibit::new("Carriage clock", 1880)]);
    assert_eq!(one.to_string(), "1 exhibit\n- Carriage clock (1880)");
    assert_eq!(Gallery(Vec::new()).to_string(), "0 exhibits");
}

#[test]
fn a_gallery_works_wherever_display_is_asked_for() {
    let one = Gallery(vec![Exhibit::new("Carriage clock", 1880)]);
    assert_eq!(shown(&one), "1 exhibit\n- Carriage clock (1880)");
}

#[test]
fn a_sign_is_plain_text_with_a_label() {
    let sign = String::from("Please do not touch");
    assert_eq!(sign.label(), "PLEASE DO NOT TOUCH");
    assert_eq!(printed(&String::from("Way out")), "WAY OUT");
}
