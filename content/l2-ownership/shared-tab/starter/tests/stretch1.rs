use l2_shared_tab::stretch1::{add_order, split_round};

fn tab_of(entries: &[(&str, u32)]) -> Vec<(String, u32)> {
    entries
        .iter()
        .map(|(name, owed)| (name.to_string(), *owed))
        .collect()
}

#[test]
fn add_order_adds_the_price_to_what_the_person_owes() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 300)]);
    add_order(&mut tab, "Ben", 525);
    assert_eq!(tab, tab_of(&[("Asha", 450), ("Ben", 825)]));
}

#[test]
fn several_orders_by_one_person_add_up() {
    let mut tab = tab_of(&[("Asha", 0)]);
    add_order(&mut tab, "Asha", 450);
    add_order(&mut tab, "Asha", 450);
    add_order(&mut tab, "Asha", 275);
    assert_eq!(tab, tab_of(&[("Asha", 1175)]));
}

#[test]
fn add_order_puts_a_newcomer_on_the_end_of_the_tab() {
    let mut tab = tab_of(&[("Asha", 450)]);
    add_order(&mut tab, "Cal", 600);
    assert_eq!(tab, tab_of(&[("Asha", 450), ("Cal", 600)]));
}

#[test]
fn a_newcomers_second_order_does_not_add_them_again() {
    let mut tab = Vec::new();
    add_order(&mut tab, "Cal", 600);
    add_order(&mut tab, "Cal", 150);
    assert_eq!(tab, tab_of(&[("Cal", 750)]));
}

#[test]
fn split_round_shares_the_price_evenly() {
    let mut tab = tab_of(&[("Asha", 450), ("Ben", 0), ("Cal", 100)]);
    split_round(&mut tab, 1500);
    assert_eq!(tab, tab_of(&[("Asha", 950), ("Ben", 500), ("Cal", 600)]));
}

#[test]
fn split_round_gives_the_spare_pence_to_the_front_of_the_tab() {
    let mut tab = tab_of(&[("Asha", 0), ("Ben", 0), ("Cal", 0)]);
    split_round(&mut tab, 1000);
    assert_eq!(tab, tab_of(&[("Asha", 334), ("Ben", 333), ("Cal", 333)]));

    let mut tab = tab_of(&[("Asha", 10), ("Ben", 20), ("Cal", 30)]);
    split_round(&mut tab, 1001);
    assert_eq!(tab, tab_of(&[("Asha", 344), ("Ben", 354), ("Cal", 363)]));
}

#[test]
fn split_round_on_an_empty_tab_does_nothing() {
    let mut tab: Vec<(String, u32)> = Vec::new();
    split_round(&mut tab, 1000);
    assert!(tab.is_empty());
}
