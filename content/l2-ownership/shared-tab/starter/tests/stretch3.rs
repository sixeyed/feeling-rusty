use l2_shared_tab::stretch3::{close, settled_names};

fn tab_of(entries: &[(&str, u32)]) -> Vec<(String, u32)> {
    entries
        .iter()
        .map(|(name, owed)| (name.to_string(), *owed))
        .collect()
}

#[test]
fn settled_names_lists_everyone_who_owes_nothing() {
    let tab = tab_of(&[("Asha", 2000), ("Ben", 0), ("Cal", 1050), ("Dee", 0)]);
    assert_eq!(settled_names(&tab), ["Ben", "Dee"]);
    // The names are copies: the tab still has its own.
    assert_eq!(tab.len(), 4);
    assert_eq!(tab[1].0, "Ben");
}

#[test]
fn close_takes_settled_people_off_the_tab() {
    let mut tab = tab_of(&[("Asha", 2000), ("Ben", 0), ("Cal", 1050)]);
    close(&mut tab, 0);
    assert_eq!(tab, tab_of(&[("Asha", 2000), ("Cal", 1050)]));
}

#[test]
fn close_copes_with_settled_people_next_to_each_other() {
    let mut tab = tab_of(&[("Asha", 0), ("Ben", 0), ("Cal", 1050), ("Dee", 0)]);
    close(&mut tab, 0);
    assert_eq!(tab, tab_of(&[("Cal", 1050)]));
}

#[test]
fn close_adds_the_tip_to_what_each_person_owes() {
    let mut tab = tab_of(&[("Asha", 2000), ("Cal", 1050)]);
    close(&mut tab, 10);
    assert_eq!(tab, tab_of(&[("Asha", 2200), ("Cal", 1155)]));
}

#[test]
fn the_tip_is_rounded_down_to_a_whole_penny() {
    let mut tab = tab_of(&[("Asha", 455), ("Ben", 99)]);
    close(&mut tab, 12);
    // 12% of 455 is 54.6 and 12% of 99 is 11.88.
    assert_eq!(tab, tab_of(&[("Asha", 509), ("Ben", 110)]));
}

#[test]
fn close_returns_the_total_due_with_the_tip_included() {
    let mut tab = tab_of(&[("Asha", 2000), ("Ben", 0), ("Cal", 1050), ("Dee", 0)]);
    assert_eq!(close(&mut tab, 10), 3355);
    assert_eq!(tab, tab_of(&[("Asha", 2200), ("Cal", 1155)]));
}

#[test]
fn closing_a_tab_where_everyone_has_settled_leaves_it_empty() {
    let mut tab = tab_of(&[("Asha", 0), ("Ben", 0)]);
    assert_eq!(close(&mut tab, 15), 0);
    assert!(tab.is_empty());
}
