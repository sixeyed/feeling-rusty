use l2_waiting_list::stretch2::{merge, restagger, swap_places};

fn waits(list: &[(&str, u32)]) -> Vec<(String, u32)> {
    list.iter()
        .map(|(name, minutes)| (name.to_string(), *minutes))
        .collect()
}

#[test]
fn swap_places_swaps_the_names_and_leaves_the_waits() {
    let mut queue = waits(&[("Asha", 10), ("Ben", 20), ("Chidi", 30)]);
    swap_places(&mut queue, 0, 2);
    assert_eq!(queue, waits(&[("Chidi", 10), ("Ben", 20), ("Asha", 30)]));
    swap_places(&mut queue, 2, 1);
    assert_eq!(queue, waits(&[("Chidi", 10), ("Asha", 20), ("Ben", 30)]));
}

#[test]
fn swap_places_with_yourself_changes_nothing() {
    let mut queue = waits(&[("Asha", 10), ("Ben", 20)]);
    swap_places(&mut queue, 1, 1);
    assert_eq!(queue, waits(&[("Asha", 10), ("Ben", 20)]));
}

#[test]
fn swap_places_moves_the_names_without_copying_them() {
    let mut queue = waits(&[("Asha", 10), ("Ben", 20), ("Chidi", 30)]);
    let asha_address = queue[0].0.as_ptr();
    let chidi_address = queue[2].0.as_ptr();
    swap_places(&mut queue, 0, 2);
    assert_eq!(
        queue[2].0.as_ptr(),
        asha_address,
        "the name Strings should change places, not be cloned"
    );
    assert_eq!(
        queue[0].0.as_ptr(),
        chidi_address,
        "the name Strings should change places, not be cloned"
    );
}

#[test]
fn merge_joins_the_names_and_removes_the_second_entry() {
    let mut queue = waits(&[("Asha", 30), ("Ben", 20), ("Chidi", 25), ("Dana", 40)]);
    merge(&mut queue, 1, 2);
    assert_eq!(
        queue,
        waits(&[("Asha", 30), ("Ben & Chidi", 25), ("Dana", 40)])
    );
}

#[test]
fn merge_keeps_the_longer_wait_whichever_entry_had_it() {
    let mut queue = waits(&[("Asha", 30), ("Ben", 20), ("Chidi", 10)]);
    merge(&mut queue, 0, 2);
    assert_eq!(queue, waits(&[("Asha & Chidi", 30), ("Ben", 20)]));
    merge(&mut queue, 0, 1);
    assert_eq!(queue, waits(&[("Asha & Chidi & Ben", 30)]));
}

#[test]
fn restagger_spaces_everyone_out_behind_the_first_person() {
    let mut queue = waits(&[("Asha", 5), ("Ben", 90), ("Chidi", 0), ("Dana", 12)]);
    restagger(&mut queue, 15);
    assert_eq!(
        queue,
        waits(&[("Asha", 5), ("Ben", 20), ("Chidi", 35), ("Dana", 50)])
    );
}

#[test]
fn restagger_copes_with_one_person_or_nobody() {
    let mut queue = waits(&[("Asha", 5)]);
    restagger(&mut queue, 15);
    assert_eq!(queue, waits(&[("Asha", 5)]));
    let mut nobody = waits(&[]);
    restagger(&mut nobody, 15);
    assert!(nobody.is_empty());
}
