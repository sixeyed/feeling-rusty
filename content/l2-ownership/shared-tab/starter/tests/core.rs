use l2_shared_tab::{join, leave, owed_by, total};

fn tab_of(entries: &[(&str, u32)]) -> Vec<(String, u32)> {
    entries
        .iter()
        .map(|(name, owed)| (name.to_string(), *owed))
        .collect()
}

#[test]
fn join_puts_a_new_person_on_the_end_owing_nothing() {
    let mut tab = tab_of(&[("Asha", 450)]);
    assert!(join(&mut tab, "Ben"));
    assert_eq!(tab, tab_of(&[("Asha", 450), ("Ben", 0)]));
}

#[test]
fn everyone_who_joins_an_empty_tab_is_on_it() {
    let mut tab = Vec::new();
    join(&mut tab, "Asha");
    join(&mut tab, "Ben");
    join(&mut tab, "Cal");
    assert_eq!(tab, tab_of(&[("Asha", 0), ("Ben", 0), ("Cal", 0)]));
}

#[test]
fn join_refuses_someone_who_is_already_on_the_tab() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 300)]);
    assert!(!join(&mut tab, "Asha"));
    assert_eq!(tab, tab_of(&[("Asha", 450), ("Ben", 300)]));
}

#[test]
fn joining_twice_only_adds_the_person_once() {
    let mut tab = tab_of(&[("Asha", 450)]);
    assert!(join(&mut tab, "Ben"));
    assert!(!join(&mut tab, "Ben"));
    assert_eq!(tab.len(), 2);
}

#[test]
fn leave_takes_the_person_off_the_tab_and_returns_what_they_owed() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 300), ("Cal", 725)]);
    assert_eq!(leave(&mut tab, "Ben"), 300);
    assert_eq!(tab, tab_of(&[("Asha", 450), ("Cal", 725)]));
    assert_eq!(owed_by(&tab, "Ben"), 0);
}

#[test]
fn the_total_drops_when_someone_leaves() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 300), ("Cal", 725)]);
    assert_eq!(total(&tab), 1475);
    leave(&mut tab, "Cal");
    assert_eq!(total(&tab), 750);
}

#[test]
fn leave_for_someone_not_on_the_tab_changes_nothing() {
    let mut tab = tab_of(&[("Asha", 450)]);
    assert_eq!(leave(&mut tab, "Dee"), 0);
    assert_eq!(tab, tab_of(&[("Asha", 450)]));
}
