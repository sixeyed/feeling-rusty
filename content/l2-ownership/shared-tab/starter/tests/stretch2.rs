use l2_shared_tab::stretch2::{cover, pay};

fn tab_of(entries: &[(&str, u32)]) -> Vec<(String, u32)> {
    entries
        .iter()
        .map(|(name, owed)| (name.to_string(), *owed))
        .collect()
}

#[test]
fn pay_takes_the_amount_off_what_the_person_owes() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 300)]);
    assert_eq!(pay(&mut tab, "Asha", 200), 0);
    assert_eq!(tab, tab_of(&[("Asha", 250), ("Ben", 300)]));
}

#[test]
fn paying_in_two_goes_clears_the_debt() {
    let mut tab = tab_of(&[("Asha", 450)]);
    pay(&mut tab, "Asha", 200);
    pay(&mut tab, "Asha", 250);
    assert_eq!(tab, tab_of(&[("Asha", 0)]));
}

#[test]
fn overpaying_clears_the_debt_and_returns_the_change() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 300)]);
    assert_eq!(pay(&mut tab, "Ben", 500), 200);
    assert_eq!(tab, tab_of(&[("Asha", 450), ("Ben", 0)]));
}

#[test]
fn someone_not_on_the_tab_gets_their_money_back() {
    let mut tab = tab_of(&[("Asha", 450)]);
    assert_eq!(pay(&mut tab, "Dee", 1000), 1000);
    assert_eq!(tab, tab_of(&[("Asha", 450)]));
}

#[test]
fn cover_moves_the_friends_debt_onto_the_payer() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 300), ("Cal", 725)]);
    assert!(cover(&mut tab, "Cal", "Asha"));
    assert_eq!(tab, tab_of(&[("Asha", 0), ("Ben", 300), ("Cal", 1175)]));
}

#[test]
fn cover_works_whichever_of_the_two_comes_first_on_the_tab() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 300), ("Cal", 725)]);
    assert!(cover(&mut tab, "Asha", "Cal"));
    assert_eq!(tab, tab_of(&[("Asha", 1175), ("Ben", 300), ("Cal", 0)]));
}

#[test]
fn cover_needs_both_people_to_be_on_the_tab() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 300)]);
    assert!(!cover(&mut tab, "Asha", "Dee"));
    assert!(!cover(&mut tab, "Dee", "Ben"));
    assert_eq!(tab, tab_of(&[("Asha", 450), ("Ben", 300)]));
}

#[test]
fn covering_yourself_changes_nothing() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 300)]);
    assert!(cover(&mut tab, "Asha", "Asha"));
    assert_eq!(tab, tab_of(&[("Asha", 450), ("Ben", 300)]));
}
