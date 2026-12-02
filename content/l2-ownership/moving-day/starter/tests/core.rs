use l2_moving_day::{box_label, count_items, has_item, manifest};

fn list_of(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn counting_borrows_the_list_so_it_can_be_counted_twice() {
    let items = list_of(&["kettle", "mugs", "toaster"]);
    assert_eq!(count_items(&items), 3);
    assert_eq!(count_items(&items), 3);
}

#[test]
fn counting_works_on_part_of_a_list() {
    let items = list_of(&["kettle", "mugs", "toaster"]);
    assert_eq!(count_items(&items[..2]), 2);
    assert_eq!(count_items(&items[3..]), 0);
}

#[test]
fn has_item_takes_a_plain_str_and_leaves_the_list_alone() {
    let items = list_of(&["kettle", "mugs"]);
    assert!(has_item(&items, "mugs"));
    assert!(!has_item(&items, "toaster"));
    assert_eq!(items, ["kettle", "mugs"]);
}

#[test]
fn has_item_accepts_a_borrowed_string_too() {
    let items = list_of(&["kettle", "mugs"]);
    let wanted = String::from("kettle");
    assert!(has_item(&items, &wanted));
    // Only borrowed, so it's still ours.
    assert_eq!(wanted, "kettle");
}

#[test]
fn box_label_borrows_the_room_name() {
    assert_eq!(box_label("Kitchen", 3), "Kitchen #3");
    let room = String::from("Loft");
    assert_eq!(box_label(&room, 12), "Loft #12");
    assert_eq!(room, "Loft");
}

#[test]
fn manifest_lists_what_is_in_the_box() {
    let items = list_of(&["kettle", "mugs"]);
    assert_eq!(
        manifest("Kitchen", 3, &items),
        "Kitchen #3 (2): kettle, mugs"
    );
    // Nothing was handed over: the same list can go on a second manifest.
    assert_eq!(manifest("Hall", 1, &items), "Hall #1 (2): kettle, mugs");
}

#[test]
fn manifest_flags_a_box_with_glasses_in_it() {
    // An array of Strings this time, not a Vec: a slice covers both.
    let items = [String::from("glasses"), String::from("mugs")];
    assert_eq!(
        manifest("Kitchen", 4, &items),
        "Kitchen #4 (2): glasses, mugs - handle with care"
    );
}
