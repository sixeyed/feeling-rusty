use l3_vending_machine::{Coin, Machine};

#[test]
fn every_coin_knows_its_value_in_pence() {
    assert_eq!(Coin::Five.value(), 5);
    assert_eq!(Coin::Ten.value(), 10);
    assert_eq!(Coin::Twenty.value(), 20);
    assert_eq!(Coin::Fifty.value(), 50);
    assert_eq!(Coin::Pound.value(), 100);
}

#[test]
fn a_new_machine_has_no_money_and_no_stock() {
    let machine = Machine::new();
    assert_eq!(machine.balance(), 0);
    assert_eq!(machine.quantity("A1"), 0);
    assert_eq!(machine.price_of("A1"), None);
}

#[test]
fn inserting_coins_adds_to_the_balance() {
    let mut machine = Machine::new();
    machine.insert(Coin::Fifty);
    machine.insert(Coin::Twenty);
    machine.insert(Coin::Five);
    assert_eq!(machine.balance(), 75);
}

#[test]
fn a_stocked_slot_has_a_price_and_a_quantity() {
    let mut machine = Machine::new();
    machine.stock("A1", "Crisps", 85, 4);
    machine.stock("B2", "Flapjack", 120, 1);
    assert_eq!(machine.price_of("A1"), Some(85));
    assert_eq!(machine.quantity("A1"), 4);
    assert_eq!(machine.price_of("B2"), Some(120));
    assert_eq!(machine.quantity("B2"), 1);
}

#[test]
fn an_unknown_slot_has_no_price_and_holds_nothing() {
    let mut machine = Machine::new();
    machine.stock("A1", "Crisps", 85, 4);
    assert_eq!(machine.price_of("Z9"), None);
    assert_eq!(machine.quantity("Z9"), 0);
}

#[test]
fn restocking_a_slot_tops_up_the_quantity_and_updates_the_price() {
    let mut machine = Machine::new();
    machine.stock("A1", "Crisps", 85, 4);
    machine.stock("A1", "Crisps", 90, 6);
    assert_eq!(machine.quantity("A1"), 10);
    assert_eq!(machine.price_of("A1"), Some(90));
}
