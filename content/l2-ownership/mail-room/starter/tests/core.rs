use l2_mail_room::{check_in, is_waiting, mark_fragile};

fn shelf_of(labels: &[&str]) -> Vec<String> {
    let mut shelf = Vec::new();
    for label in labels {
        shelf.push(label.to_string());
    }
    shelf
}

#[test]
fn is_waiting_finds_a_parcel_by_its_exact_label() {
    let shelf = shelf_of(&["Asha: boots", "Ben: kettle"]);
    assert!(is_waiting(&shelf, "Ben: kettle"));
    assert!(!is_waiting(&shelf, "Ben: toaster"));
    assert!(!is_waiting(&shelf, "Ben"), "the whole label has to match");
}

#[test]
fn is_waiting_only_borrows_so_the_shelf_can_be_asked_again() {
    let shelf = shelf_of(&["Asha: boots", "Ben: kettle"]);
    let label = String::from("Asha: boots");
    assert!(is_waiting(&shelf, &label));
    assert!(is_waiting(&shelf, &label), "same shelf, same label, again");
    assert_eq!(shelf.len(), 2);
    assert!(!is_waiting(&[], &label), "nothing waits on an empty shelf");
}

#[test]
fn check_in_puts_the_parcel_at_the_end_and_counts_the_shelf() {
    let mut shelf = shelf_of(&["Asha: boots"]);
    let parcel = String::from("Ben: kettle");
    assert_eq!(check_in(&mut shelf, parcel), 2);
    assert_eq!(check_in(&mut shelf, String::from("Cleo: maps")), 3);
    assert_eq!(shelf, ["Asha: boots", "Ben: kettle", "Cleo: maps"]);
}

#[test]
fn check_in_works_on_an_empty_shelf() {
    let mut shelf = Vec::new();
    assert_eq!(check_in(&mut shelf, String::from("Asha: boots")), 1);
    assert!(is_waiting(&shelf, "Asha: boots"));
}

#[test]
fn mark_fragile_adds_the_marker_to_the_end_of_the_label() {
    let parcel = String::from("Dmitri: wine glasses");
    let parcel = mark_fragile(parcel);
    assert_eq!(parcel, "Dmitri: wine glasses [FRAGILE]");
}

#[test]
fn mark_fragile_does_not_mark_a_parcel_twice() {
    let parcel = mark_fragile(String::from("Dmitri: wine glasses"));
    let parcel = mark_fragile(parcel);
    assert_eq!(parcel, "Dmitri: wine glasses [FRAGILE]");
}

#[test]
fn a_parcel_can_be_marked_and_then_checked_in() {
    let mut shelf = shelf_of(&["Asha: boots"]);
    let parcel = mark_fragile(String::from("Eve: mirror"));
    check_in(&mut shelf, parcel);
    assert!(is_waiting(&shelf, "Eve: mirror [FRAGILE]"));
    assert!(!is_waiting(&shelf, "Eve: mirror"));
}
