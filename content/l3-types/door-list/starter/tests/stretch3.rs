use l3_door_list::stretch3::{add_plus_one, badge};
use std::collections::HashMap;

/// A plus-ones map with an empty entry for each guest on the list.
fn guest_list(guests: &[&str]) -> HashMap<String, Vec<String>> {
    let mut plus_ones = HashMap::new();
    for guest in guests {
        plus_ones.insert(guest.to_string(), Vec::new());
    }
    plus_ones
}

#[test]
fn add_plus_one_puts_the_friend_with_the_guest() {
    let mut plus_ones = guest_list(&["Asha", "Ben"]);
    assert!(add_plus_one(&mut plus_ones, "Asha", "Zed"));
    assert_eq!(plus_ones.get("Asha"), Some(&vec![String::from("Zed")]));
    assert_eq!(plus_ones.get("Ben"), Some(&Vec::new()));
}

#[test]
fn a_guest_can_bring_more_than_one_friend() {
    let mut plus_ones = guest_list(&["Asha"]);
    add_plus_one(&mut plus_ones, "Asha", "Yan");
    add_plus_one(&mut plus_ones, "Asha", "Zed");
    assert_eq!(
        plus_ones.get("Asha"),
        Some(&vec![String::from("Yan"), String::from("Zed")])
    );
}

#[test]
fn someone_not_on_the_list_cannot_bring_a_plus_one() {
    let mut plus_ones = guest_list(&["Asha"]);
    assert!(!add_plus_one(&mut plus_ones, "Mo", "Zed"));
    assert_eq!(plus_ones.len(), 1);
    assert_eq!(plus_ones.get("Mo"), None);
}

#[test]
fn a_guest_on_their_own_gets_just_their_name() {
    let plus_ones = guest_list(&["Asha"]);
    assert_eq!(badge(&plus_ones, "Asha"), "Asha");
}

#[test]
fn the_badge_shows_how_many_friends_the_guest_brought() {
    let mut plus_ones = guest_list(&["Asha", "Ben"]);
    add_plus_one(&mut plus_ones, "Asha", "Yan");
    add_plus_one(&mut plus_ones, "Asha", "Zed");
    add_plus_one(&mut plus_ones, "Ben", "Xin");
    assert_eq!(badge(&plus_ones, "Asha"), "Asha +2");
    assert_eq!(badge(&plus_ones, "Ben"), "Ben +1");
}

#[test]
fn the_badge_for_someone_not_on_the_list_says_so() {
    let plus_ones = guest_list(&["Asha"]);
    assert_eq!(badge(&plus_ones, "Mo"), "Mo (not on the list)");
}
