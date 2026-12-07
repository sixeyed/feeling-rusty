use l3_door_list::stretch2::{gatecrashers, invited_and_inside, no_shows};
use std::collections::HashSet;

fn set_of(names: &[&str]) -> HashSet<String> {
    let mut set = HashSet::new();
    for name in names {
        set.insert(name.to_string());
    }
    set
}

#[test]
fn no_shows_are_on_the_list_but_not_inside() {
    let list = set_of(&["Asha", "Ben", "Cal", "Dee"]);
    let inside = set_of(&["Asha", "Cal", "Zed"]);
    assert_eq!(no_shows(&list, &inside), set_of(&["Ben", "Dee"]));
}

#[test]
fn gatecrashers_are_inside_but_not_on_the_list() {
    let list = set_of(&["Asha", "Ben", "Cal", "Dee"]);
    let inside = set_of(&["Asha", "Cal", "Yan", "Zed"]);
    assert_eq!(gatecrashers(&list, &inside), set_of(&["Yan", "Zed"]));
}

#[test]
fn invited_and_inside_is_everyone_on_the_list_who_came() {
    let list = set_of(&["Asha", "Ben", "Cal", "Dee"]);
    let inside = set_of(&["Asha", "Cal", "Zed"]);
    assert_eq!(invited_and_inside(&list, &inside), set_of(&["Asha", "Cal"]));
}

#[test]
fn before_anyone_arrives_everyone_on_the_list_is_a_no_show() {
    let list = set_of(&["Asha", "Ben", "Cal"]);
    let inside = set_of(&[]);
    assert_eq!(no_shows(&list, &inside), list);
    assert!(gatecrashers(&list, &inside).is_empty());
    assert!(invited_and_inside(&list, &inside).is_empty());
}

#[test]
fn everyone_on_the_list_either_came_or_did_not() {
    let list = set_of(&["Asha", "Ben", "Cal", "Dee", "Eve"]);
    let inside = set_of(&["Ben", "Eve", "Yan", "Zed"]);
    let missing = no_shows(&list, &inside);
    let came = invited_and_inside(&list, &inside);
    assert_eq!(missing.len() + came.len(), list.len());
    for name in &list {
        assert!(missing.contains(name) != came.contains(name));
    }
}
