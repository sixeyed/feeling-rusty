use l2_mail_room::{collect_for, unload};

fn shelf_of(labels: &[&str]) -> Vec<String> {
    let mut shelf = Vec::new();
    for label in labels {
        shelf.push(label.to_string());
    }
    shelf
}

#[test]
fn unload_moves_every_parcel_from_the_van_to_the_end_of_the_shelf() {
    let mut van = shelf_of(&["Ben: kettle", "Cleo: maps"]);
    let mut shelf = shelf_of(&["Asha: boots"]);
    assert_eq!(unload(&mut van, &mut shelf), 2);
    assert_eq!(shelf, ["Asha: boots", "Ben: kettle", "Cleo: maps"]);
    assert!(van.is_empty(), "the parcels moved, so the van is empty");
}

#[test]
fn unload_leaves_a_van_that_can_do_another_run() {
    let mut van = shelf_of(&["Asha: boots"]);
    let mut shelf = Vec::new();
    unload(&mut van, &mut shelf);
    van.push(String::from("Ben: kettle"));
    van.push(String::from("Cleo: maps"));
    assert_eq!(unload(&mut van, &mut shelf), 2);
    assert_eq!(shelf, ["Asha: boots", "Ben: kettle", "Cleo: maps"]);
    assert_eq!(unload(&mut van, &mut shelf), 0, "nothing left to unload");
}

#[test]
fn collect_for_hands_over_the_parcels_and_takes_them_off_the_shelf() {
    let mut shelf = shelf_of(&["Asha: boots", "Ben: kettle", "Asha: seeds", "Cleo: maps"]);
    let collected = collect_for(&mut shelf, "Asha");
    assert_eq!(collected, ["Asha: boots", "Asha: seeds"]);
    assert_eq!(shelf, ["Ben: kettle", "Cleo: maps"]);
}

#[test]
fn collect_for_does_not_skip_parcels_that_sit_side_by_side() {
    let mut shelf = shelf_of(&["Ben: kettle", "Asha: boots", "Asha: seeds", "Asha: twine"]);
    let name = String::from("Asha");
    let collected = collect_for(&mut shelf, &name);
    assert_eq!(collected, ["Asha: boots", "Asha: seeds", "Asha: twine"]);
    assert_eq!(shelf, ["Ben: kettle"]);
    assert_eq!(name, "Asha", "the caller still has the name");
}

#[test]
fn collect_for_gives_an_empty_list_when_nothing_matches() {
    let mut shelf = shelf_of(&["Asha: boots", "Ben: kettle"]);
    let collected = collect_for(&mut shelf, "Cleo");
    assert!(collected.is_empty());
    assert_eq!(shelf, ["Asha: boots", "Ben: kettle"]);
}

#[test]
fn collected_parcels_belong_to_the_caller() {
    let mut shelf = shelf_of(&["Asha: boots", "Ben: kettle"]);
    let mut collected = collect_for(&mut shelf, "Ben");
    collected[0].push_str(" (signed for)");
    let mut other_shelf = Vec::new();
    assert_eq!(unload(&mut collected, &mut other_shelf), 1);
    assert_eq!(other_shelf, ["Ben: kettle (signed for)"]);
    assert_eq!(shelf, ["Asha: boots"]);
}
