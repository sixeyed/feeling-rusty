use l2_waiting_list::{call_next, into_groups, join_all};

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

#[test]
fn call_next_returns_the_front_name_and_shortens_the_list() {
    let mut queue = names(&["Asha", "Ben", "Chidi"]);
    assert_eq!(call_next(&mut queue), "Asha");
    assert_eq!(queue, ["Ben", "Chidi"]);
    assert_eq!(call_next(&mut queue), "Ben");
    assert_eq!(queue, ["Chidi"]);
}

#[test]
fn call_next_hands_over_the_name_itself_not_a_copy() {
    let mut queue = names(&["Asha", "Ben"]);
    let text_address = queue[0].as_ptr();
    let called = call_next(&mut queue);
    assert_eq!(
        called.as_ptr(),
        text_address,
        "the returned String should be the one that was in the list, moved out, not a clone of it"
    );
}

#[test]
fn join_all_adds_the_party_in_order_and_counts_them() {
    let mut queue = names(&["Asha"]);
    let joined = join_all(&mut queue, names(&["Ben", "Chidi", "Dana"]));
    assert_eq!(joined, 3);
    assert_eq!(queue, ["Asha", "Ben", "Chidi", "Dana"]);
}

#[test]
fn join_all_with_an_empty_party_changes_nothing() {
    let mut queue = names(&["Asha"]);
    assert_eq!(join_all(&mut queue, Vec::new()), 0);
    assert_eq!(queue, ["Asha"]);
}

#[test]
fn join_all_moves_the_names_in_without_copying_them() {
    let mut queue = names(&["Asha"]);
    let party = names(&["Ben", "Chidi"]);
    let ben_address = party[0].as_ptr();
    let chidi_address = party[1].as_ptr();
    join_all(&mut queue, party);
    assert_eq!(
        queue[1].as_ptr(),
        ben_address,
        "the party's Strings should move into the list, not be cloned"
    );
    assert_eq!(
        queue[2].as_ptr(),
        chidi_address,
        "the party's Strings should move into the list, not be cloned"
    );
}

#[test]
fn into_groups_starts_a_new_group_when_one_is_full() {
    let groups = into_groups(names(&["Asha", "Ben", "Chidi", "Dana"]), 2);
    assert_eq!(groups, [names(&["Asha", "Ben"]), names(&["Chidi", "Dana"])]);
}

#[test]
fn into_groups_puts_the_leftovers_in_a_smaller_last_group() {
    let groups = into_groups(names(&["Asha", "Ben", "Chidi", "Dana", "Elif"]), 3);
    assert_eq!(
        groups,
        [names(&["Asha", "Ben", "Chidi"]), names(&["Dana", "Elif"])]
    );
    let nobody = into_groups(Vec::new(), 3);
    assert!(nobody.is_empty());
}
