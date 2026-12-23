//! Stretch 3: a second property, the round trip.
//!
//! Your `round_trip` is tried here with printers and parsers that are
//! wrong on purpose, which it should object to, and with a pair that is
//! right, which it should pass.

mod common;

use common::{scanner_inputs, SCAN, SEED};
use l10_parcel_scanner::{first_crash, parse_label, print_label, round_trip, Label, LabelError};

/// A scan that runs `round_trip` with `parse` and `print` over the inputs
/// from `seed`, and returns the first input it objects to.
fn objection(
    seed: u64,
    parse: fn(&str) -> Result<Label<'_>, LabelError>,
    print: fn(&Label<'_>) -> String,
) -> Option<String> {
    first_crash(scanner_inputs(seed, SCAN), |data| {
        round_trip(data, parse, print)
    })
    .map(|input| String::from_utf8_lossy(&input).into_owned())
}

/// A printer that is right: every field, in the form `parse_label` reads.
fn good_printer(label: &Label<'_>) -> String {
    format!(
        "postcode: {}\ntown: {}\nweight: {}.{:03}kg\ntracking: {}\nstreet: {}\nname: {}\n",
        label.postcode,
        label.town,
        label.weight_grams / 1000,
        label.weight_grams % 1000,
        label.tracking,
        label.street,
        label.name,
    )
}

/// Forgets the town.
fn printer_without_the_town(label: &Label<'_>) -> String {
    good_printer(label).replace(&format!("town: {}\n", label.town), "")
}

/// Puts the name where the street goes, and the street where the name goes.
fn printer_that_swaps_name_and_street(label: &Label<'_>) -> String {
    good_printer(&Label {
        name: label.street,
        street: label.name,
        ..label.clone()
    })
}

/// Writes 45 grams as `0.45kg`, which doesn't read back.
fn printer_without_leading_zeros(label: &Label<'_>) -> String {
    format!(
        "tracking: {}\nname: {}\nstreet: {}\ntown: {}\npostcode: {}\nweight: {}.{}kg\n",
        label.tracking,
        label.name,
        label.street,
        label.town,
        label.postcode,
        label.weight_grams / 1000,
        label.weight_grams % 1000,
    )
}

/// Adds a gram for the packaging every time it reads a label, so a label
/// read twice is two grams heavier than the parcel.
fn parser_that_adds_a_gram(text: &str) -> Result<Label<'_>, LabelError> {
    parse_label(text).map(|label| Label {
        weight_grams: label.weight_grams + 1,
        ..label
    })
}

#[test]
fn a_parser_and_printer_that_agree_get_no_objection() {
    if let Some(input) = objection(SEED, parse_label, good_printer) {
        panic!("round_trip objected to a printer that is right, on:\n{input:?}");
    }
}

#[test]
fn objects_to_a_printer_that_forgets_a_field() {
    assert!(
        objection(SEED, parse_label, printer_without_the_town).is_some(),
        "the printed label has no town, so it can't read back as the same label"
    );
}

#[test]
fn objects_to_a_printer_that_swaps_two_fields() {
    assert!(
        objection(SEED, parse_label, printer_that_swaps_name_and_street).is_some(),
        "the printed label reads back, but with the name and street the wrong way round"
    );
}

#[test]
fn objects_to_a_parser_that_reads_its_own_output_differently() {
    assert!(
        objection(SEED, parser_that_adds_a_gram, good_printer).is_some(),
        "reading the printed label back gives a weight a gram heavier than the label printed"
    );
}

#[test]
fn objects_to_weights_written_without_their_leading_zeros() {
    assert!(
        objection(SEED, parse_label, printer_without_leading_zeros).is_some(),
        "45 grams written as 0.45kg doesn't read back"
    );
}

#[test]
fn print_label_survives_the_round_trip() {
    if let Some(input) = objection(SEED, parse_label, print_label) {
        panic!("print_label doesn't round-trip this label:\n{input:?}");
    }
    let label = parse_label("tracking: OL000001\nname: Ravi Shah\nstreet: 12 Mill Lane\ntown: Halifax\npostcode: HX1 1QE\nweight: 2.075kg\n")
        .expect("a good label");
    let printed = print_label(&label);
    assert_eq!(
        parse_label(&printed),
        Ok(label),
        "2075 grams, printed as {printed:?}"
    );
}
