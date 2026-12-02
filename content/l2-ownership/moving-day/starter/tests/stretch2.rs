use l2_moving_day::{mark_fragile, remove_item, tag_all};

fn list_of(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

/// A String with room to grow, so adding to it never needs a bigger buffer.
fn roomy(text: &str) -> String {
    let mut s = String::with_capacity(64);
    s.push_str(text);
    s
}

#[test]
fn mark_fragile_changes_the_callers_label() {
    let mut label = String::from("Kitchen #3");
    mark_fragile(&mut label);
    assert_eq!(label, "Kitchen #3 [FRAGILE]");
}

#[test]
fn mark_fragile_reuses_the_labels_buffer() {
    let mut label = roomy("Kitchen #3");
    let text_address = label.as_ptr();
    let capacity = label.capacity();
    mark_fragile(&mut label);
    assert_eq!(label, "Kitchen #3 [FRAGILE]");
    // There was room, so the text grew where it stood.
    assert_eq!(label.as_ptr(), text_address);
    assert_eq!(label.capacity(), capacity);
}

#[test]
fn remove_item_takes_out_every_match_and_counts_them() {
    let mut items = list_of(&["mugs", "kettle", "mugs", "toaster"]);
    assert_eq!(remove_item(&mut items, "mugs"), 2);
    assert_eq!(items, ["kettle", "toaster"]);
    // Nothing called that: nothing changes.
    assert_eq!(remove_item(&mut items, "piano"), 0);
    assert_eq!(items, ["kettle", "toaster"]);
}

#[test]
fn remove_item_copes_with_matches_side_by_side() {
    let mut items = list_of(&["mugs", "mugs", "kettle", "mugs"]);
    assert_eq!(remove_item(&mut items, "mugs"), 3);
    assert_eq!(items, ["kettle"]);
}

#[test]
fn remove_item_keeps_the_list_and_the_survivors_where_they_are() {
    let mut items = list_of(&["kettle", "mugs", "toaster"]);
    let list_address = items.as_ptr();
    let capacity = items.capacity();
    let kettle_address = items[0].as_ptr();
    let toaster_address = items[2].as_ptr();
    remove_item(&mut items, "mugs");
    // Same list buffer, and the Strings left in it still own the same text.
    assert_eq!(items.as_ptr(), list_address);
    assert_eq!(items.capacity(), capacity);
    assert_eq!(items[0].as_ptr(), kettle_address);
    assert_eq!(items[1].as_ptr(), toaster_address);
}

#[test]
fn tag_all_writes_the_room_on_every_item_in_place() {
    let mut items = vec![roomy("kettle"), roomy("mugs")];
    let list_address = items.as_ptr();
    let kettle_address = items[0].as_ptr();
    tag_all(&mut items, "Kitchen");
    assert_eq!(items, ["kettle (Kitchen)", "mugs (Kitchen)"]);
    assert_eq!(items.as_ptr(), list_address);
    assert_eq!(items[0].as_ptr(), kettle_address);
}

#[test]
fn tag_all_can_tag_just_part_of_a_list() {
    let mut items = list_of(&["sofa", "kettle", "mugs"]);
    tag_all(&mut items[1..], "Kitchen");
    assert_eq!(items, ["sofa", "kettle (Kitchen)", "mugs (Kitchen)"]);
}
