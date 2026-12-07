use l3_door_list::Door;

#[test]
fn a_new_door_has_nobody_inside() {
    let door = Door::new();
    assert_eq!(door.headcount(), 0);
    assert!(!door.is_inside("Asha"));
}

#[test]
fn a_guest_who_arrives_is_inside() {
    let mut door = Door::new();
    assert!(door.arrive("Asha"));
    assert!(door.is_inside("Asha"));
    assert!(!door.is_inside("Ben"));
}

#[test]
fn a_guest_who_arrives_twice_is_only_let_in_once() {
    let mut door = Door::new();
    assert!(door.arrive("Asha"));
    assert!(!door.arrive("Asha"));
}

#[test]
fn the_headcount_counts_each_guest_once() {
    let mut door = Door::new();
    door.arrive("Asha");
    door.arrive("Ben");
    door.arrive("Asha");
    door.arrive("Cal");
    door.arrive("Ben");
    assert_eq!(door.headcount(), 3);
}

#[test]
fn a_guest_who_arrived_twice_and_leaves_once_has_gone() {
    let mut door = Door::new();
    door.arrive("Asha");
    door.arrive("Ben");
    door.arrive("Asha");
    assert!(door.leave("Asha"));
    assert!(!door.is_inside("Asha"));
    assert_eq!(door.headcount(), 1);
}

#[test]
fn leaving_when_not_inside_changes_nothing() {
    let mut door = Door::new();
    door.arrive("Asha");
    assert!(!door.leave("Ben"));
    assert_eq!(door.headcount(), 1);
}

#[test]
fn a_guest_can_leave_and_come_back() {
    let mut door = Door::new();
    door.arrive("Asha");
    door.leave("Asha");
    assert!(door.arrive("Asha"));
    assert!(door.is_inside("Asha"));
}
