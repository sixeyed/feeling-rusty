use l2_mail_room::{count_for, dispatch, relabel};

fn shelf_of(labels: &[&str]) -> Vec<String> {
    let mut shelf = Vec::new();
    for label in labels {
        shelf.push(label.to_string());
    }
    shelf
}

#[test]
fn count_for_counts_the_labels_that_start_with_the_name() {
    let shelf = shelf_of(&["Asha: boots", "Ben: kettle", "Asha: seeds"]);
    assert_eq!(count_for(&shelf, "Asha"), 2);
    assert_eq!(count_for(&shelf, "Ben"), 1);
    assert_eq!(count_for(&shelf, "Cleo"), 0);
    assert_eq!(shelf.len(), 3, "the shelf is still the caller's to use");
}

#[test]
fn count_for_leaves_the_caller_holding_the_name() {
    let shelf = shelf_of(&["Asha: boots", "Ben: kettle", "Asha: seeds"]);
    let name = String::from("Asha");
    let count = count_for(&shelf, &name);
    assert_eq!(format!("{count} for {name}"), "2 for Asha");
}

#[test]
fn relabel_swaps_the_old_label_for_the_new_one() {
    let mut shelf = shelf_of(&["Asha: boots", "Ben: kettle"]);
    let old = String::from("Ben: kettle");
    let new = String::from("Ben: kettle (room 4)");
    assert!(relabel(&mut shelf, &old, new));
    assert_eq!(shelf, ["Asha: boots", "Ben: kettle (room 4)"]);
    assert_eq!(old, "Ben: kettle", "the caller still has the old label");
}

#[test]
fn relabel_changes_only_the_first_of_two_identical_parcels() {
    let mut shelf = shelf_of(&["Cleo: maps", "Asha: boots", "Cleo: maps"]);
    assert!(relabel(
        &mut shelf,
        "Cleo: maps",
        String::from("Cleo: atlas")
    ));
    assert_eq!(shelf, ["Cleo: atlas", "Asha: boots", "Cleo: maps"]);
}

#[test]
fn relabel_says_false_and_changes_nothing_when_the_label_is_not_there() {
    let mut shelf = shelf_of(&["Asha: boots"]);
    assert!(!relabel(
        &mut shelf,
        "Ben: kettle",
        String::from("Ben: urn")
    ));
    assert_eq!(shelf, ["Asha: boots"]);
}

#[test]
fn dispatch_takes_the_van_and_gives_back_a_manifest() {
    let van = shelf_of(&["Asha: boots", "Ben: kettle"]);
    let manifest = dispatch(van);
    assert_eq!(manifest, "Dispatched 2 [Asha: boots] [Ben: kettle]");
}

#[test]
fn dispatch_copes_with_an_empty_van() {
    assert_eq!(dispatch(Vec::new()), "Dispatched 0");
}
