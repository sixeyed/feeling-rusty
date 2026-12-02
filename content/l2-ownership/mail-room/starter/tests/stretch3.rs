use l2_mail_room::{oldest, overflow, recipient};

fn shelf_of(labels: &[&str]) -> Vec<String> {
    let mut shelf = Vec::new();
    for label in labels {
        shelf.push(label.to_string());
    }
    shelf
}

#[test]
fn recipient_is_the_part_of_the_label_before_the_colon() {
    assert_eq!(recipient("Asha: boots"), "Asha");
    assert_eq!(recipient("Dmitri: wine glasses [FRAGILE]"), "Dmitri");
    assert_eq!(recipient("Ben: kettle: the red one"), "Ben");
}

#[test]
fn recipient_is_the_whole_label_when_there_is_no_colon() {
    assert_eq!(recipient("Front desk"), "Front desk");
    assert_eq!(recipient(""), "");
}

#[test]
fn recipient_borrows_from_a_label_the_caller_keeps() {
    let label = String::from("Cleo: maps");
    let name = recipient(&label);
    assert_eq!(
        format!("{name} has a parcel ({label})"),
        "Cleo has a parcel (Cleo: maps)"
    );
}

#[test]
fn oldest_is_the_first_label_on_the_shelf() {
    let shelf = shelf_of(&["Asha: boots", "Ben: kettle", "Cleo: maps"]);
    assert_eq!(oldest(&shelf), "Asha: boots");
    assert_eq!(
        oldest(&shelf[1..]),
        "Ben: kettle",
        "works on part of a shelf"
    );
    assert_eq!(recipient(oldest(&shelf)), "Asha");
    assert_eq!(shelf.len(), 3);
}

#[test]
fn oldest_is_empty_text_for_an_empty_shelf() {
    let shelf: Vec<String> = Vec::new();
    assert_eq!(oldest(&shelf), "");
}

#[test]
fn overflow_is_the_parcels_past_the_capacity() {
    let shelf = shelf_of(&["Asha: boots", "Ben: kettle", "Cleo: maps"]);
    assert_eq!(overflow(&shelf, 1), ["Ben: kettle", "Cleo: maps"]);
    assert_eq!(overflow(&shelf, 2), ["Cleo: maps"]);
    assert_eq!(oldest(overflow(&shelf, 2)), "Cleo: maps");
    assert_eq!(shelf.len(), 3, "nothing was taken off the shelf");
}

#[test]
fn overflow_is_empty_when_everything_fits() {
    let shelf = shelf_of(&["Asha: boots", "Ben: kettle"]);
    assert!(overflow(&shelf, 2).is_empty());
    assert!(overflow(&shelf, 10).is_empty());
    let two = [String::from("Asha: boots"), String::from("Ben: kettle")];
    assert_eq!(overflow(&two, 0).len(), 2, "works on an array as well");
}
