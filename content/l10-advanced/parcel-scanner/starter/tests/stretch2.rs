//! Stretch 2: measuring allocations.
//!
//! This file installs a counting allocator for its whole test binary. It
//! counts per thread, so tests running side by side don't add to each
//! other's counts; `tests/counting/mod.rs` says how.

mod common;
mod counting;

use std::hint::black_box;

use common::{good_labels, scanner_inputs, SCAN, SEED};
use counting::{allocations_in, Counting};
use l10_parcel_scanner::parse_label;

#[global_allocator]
static COUNTER: Counting = Counting;

/// The budget: on average, at most one allocation for each label read.
const BUDGET_PER_LABEL: usize = 1;

#[test]
fn the_counter_counts_one_string_as_one_allocation() {
    assert_eq!(allocations_in(|| String::from("parcel")), 1);
    assert_eq!(allocations_in(|| "parcel".len()), 0);
}

#[test]
fn a_label_borrows_its_text_from_what_was_scanned() {
    let text = good_labels(SEED, 1).remove(0);
    let label = parse_label(&text).expect("a good label");
    let fields = [
        ("tracking", label.tracking.as_ptr()),
        ("name", label.name.as_ptr()),
        ("street", label.street.as_ptr()),
        ("town", label.town.as_ptr()),
        ("postcode", label.postcode.as_ptr()),
    ];
    let scanned = text.as_bytes().as_ptr_range();
    for (field, start) in fields {
        assert!(
            scanned.contains(&start),
            "the {field} should be a slice of the scanned text, not a copy of it"
        );
    }
}

#[test]
fn reading_a_hundred_good_labels_stays_within_the_budget() {
    let labels = good_labels(SEED, 100);
    // Each result goes through `black_box`, so that the compiler can't see
    // a label is thrown away unread and leave out the allocations made for it.
    let count = allocations_in(|| {
        labels
            .iter()
            .map(|text| black_box(parse_label(text)))
            .filter(Result::is_ok)
            .count()
    });
    let budget = BUDGET_PER_LABEL * labels.len();
    assert!(
        count <= budget,
        "parse_label made {count} allocations reading {} labels: the budget is {budget}",
        labels.len()
    );
}

#[test]
fn refusing_bad_labels_stays_within_the_budget_too() {
    let texts: Vec<String> = scanner_inputs(SEED, SCAN)
        .into_iter()
        .filter_map(|data| String::from_utf8(data).ok())
        .collect();
    let count = allocations_in(|| {
        texts
            .iter()
            .map(|text| black_box(parse_label(text)))
            .filter(Result::is_err)
            .count()
    });
    let budget = BUDGET_PER_LABEL * texts.len();
    assert!(
        count <= budget,
        "parse_label made {count} allocations reading {} scanned inputs: the budget is {budget}",
        texts.len()
    );
}

#[test]
fn the_fields_read_the_same_as_before() {
    let text = "weight: 0.045kg\n  name :  Zoë Brontë  \ntracking: HX004211\nstreet: 3 Canal Wharf\n\ntown: Todmorden\npostcode: OL14 5QR\n";
    let label = parse_label(text).expect("a good label");
    assert_eq!(label.tracking, "HX004211");
    assert_eq!(label.name, "Zoë Brontë");
    assert_eq!(label.street, "3 Canal Wharf");
    assert_eq!(label.town, "Todmorden");
    assert_eq!(label.postcode, "OL14 5QR");
    assert_eq!(label.weight_grams, 45);
}
