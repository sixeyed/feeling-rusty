use l3_vending_machine::{Coin, Machine, VendError};

/// Crisps at 85p (two left), a 120p flapjack (one left), and an empty slot.
fn stocked() -> Machine {
    let mut machine = Machine::new();
    machine.stock("A1", "Crisps", 85, 2);
    machine.stock("B2", "Flapjack", 120, 1);
    machine.stock("C3", "Mints", 60, 0);
    machine
}

#[test]
fn vend_returns_the_name_of_the_item() {
    let mut machine = stocked();
    machine.insert(Coin::Pound);
    assert_eq!(machine.vend("A1"), Ok(String::from("Crisps")));
}

#[test]
fn vend_takes_the_price_off_the_balance() {
    let mut machine = stocked();
    machine.insert(Coin::Pound);
    machine.vend("A1").unwrap();
    assert_eq!(machine.balance(), 15);
}

#[test]
fn vend_takes_one_item_out_of_the_slot() {
    let mut machine = stocked();
    machine.insert(Coin::Pound);
    machine.vend("A1").unwrap();
    assert_eq!(machine.quantity("A1"), 1);
}

#[test]
fn an_unknown_code_is_reported_along_with_the_code() {
    let mut machine = stocked();
    machine.insert(Coin::Pound);
    assert_eq!(
        machine.vend("Z9"),
        Err(VendError::UnknownCode(String::from("Z9")))
    );
}

#[test]
fn an_empty_slot_is_sold_out_however_much_money_went_in() {
    let mut machine = stocked();
    assert_eq!(machine.vend("C3"), Err(VendError::SoldOut));
    machine.insert(Coin::Pound);
    assert_eq!(machine.vend("C3"), Err(VendError::SoldOut));
}

#[test]
fn too_little_money_reports_how_much_more_is_needed() {
    let mut machine = stocked();
    machine.insert(Coin::Fifty);
    machine.insert(Coin::Twenty);
    assert_eq!(
        machine.vend("B2"),
        Err(VendError::InsufficientFunds { short_by: 50 })
    );
}

#[test]
fn a_refused_vend_changes_nothing() {
    let mut machine = stocked();
    machine.insert(Coin::Fifty);
    assert!(machine.vend("A1").is_err());
    assert_eq!(machine.balance(), 50);
    assert_eq!(machine.quantity("A1"), 2);
}
