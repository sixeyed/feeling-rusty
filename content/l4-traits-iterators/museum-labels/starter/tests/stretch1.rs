use l4_museum_labels::stretch1::{Label, Specimen};
use l4_museum_labels::{Case, Exhibit};

/// Works for anything with a label, whatever its type.
fn shown<T: Label>(item: &T) -> String {
    format!("{item}")
}

/// Works for anything with a label, whatever its type.
fn printed<T: Label>(item: &T) -> String {
    item.label()
}

#[test]
fn an_exhibits_label_is_its_text_in_capitals() {
    let sextant = Exhibit::new("Brass sextant", 1790);
    assert_eq!(sextant.label(), "BRASS SEXTANT (1790)");
    assert_eq!(printed(&sextant), "BRASS SEXTANT (1790)");
}

#[test]
fn a_specimen_displays_as_its_name_and_where_it_was_found() {
    let ammonite = Specimen::new("Ammonite", "Lyme Regis");
    assert_eq!(ammonite.to_string(), "Ammonite, found at Lyme Regis");
    assert_eq!(format!("{ammonite}"), "Ammonite, found at Lyme Regis");
}

#[test]
fn a_specimens_label_is_its_text_in_capitals() {
    let ammonite = Specimen::new("Ammonite", "Lyme Regis");
    assert_eq!(ammonite.label(), "AMMONITE, FOUND AT LYME REGIS");
    assert_eq!(printed(&ammonite), "AMMONITE, FOUND AT LYME REGIS");
}

#[test]
fn anything_with_a_label_can_be_displayed() {
    assert_eq!(
        shown(&Exhibit::new("Ship's compass", 1820)),
        "Ship's compass (1820)"
    );
    assert_eq!(
        shown(&Specimen::new("Trilobite", "Wenlock Edge")),
        "Trilobite, found at Wenlock Edge"
    );
}

#[test]
fn a_case_of_labelled_items_has_a_label() {
    let mut case = Case::new("Navigation");
    case.add(Exhibit::new("Brass sextant", 1790));
    case.add(Exhibit::new("Ship's compass", 1820));
    assert_eq!(
        case.label(),
        "NAVIGATION [BRASS SEXTANT (1790); SHIP'S COMPASS (1820)]"
    );

    let mut shore = Case::new("Shore");
    shore.add(Specimen::new("Ammonite", "Lyme Regis"));
    assert_eq!(printed(&shore), "SHORE [AMMONITE, FOUND AT LYME REGIS]");
}
