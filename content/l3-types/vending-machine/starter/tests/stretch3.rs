use l3_vending_machine::{make_change, Coin, Machine};

#[test]
fn change_uses_the_fewest_coins_largest_first() {
    assert_eq!(
        make_change(185),
        Some(vec![
            Coin::Pound,
            Coin::Fifty,
            Coin::Twenty,
            Coin::Ten,
            Coin::Five
        ])
    );
    assert_eq!(make_change(40), Some(vec![Coin::Twenty, Coin::Twenty]));
}

#[test]
fn change_for_nothing_is_no_coins() {
    assert_eq!(make_change(0), Some(vec![]));
}

#[test]
fn amounts_that_coins_cannot_make_give_none() {
    assert_eq!(make_change(3), None);
    assert_eq!(make_change(28), None);
}

#[test]
fn change_always_adds_up_to_the_amount() {
    for amount in (0..=400).step_by(5) {
        let coins = make_change(amount).unwrap();
        let mut total = 0;
        for coin in coins {
            total += coin.value();
        }
        assert_eq!(total, amount);
    }
}

#[test]
fn refund_pays_out_the_balance_and_empties_it() {
    let mut machine = Machine::new();
    machine.stock("A1", "Crisps", 85, 2);
    machine.insert(Coin::Pound);
    machine.insert(Coin::Twenty);
    machine.vend("A1").unwrap();
    assert_eq!(
        machine.refund(),
        Some(vec![Coin::Twenty, Coin::Ten, Coin::Five])
    );
    assert_eq!(machine.balance(), 0);
}

#[test]
fn refund_keeps_the_balance_when_exact_change_is_impossible() {
    let mut machine = Machine::new();
    machine.stock("D4", "Gum", 72, 1);
    machine.insert(Coin::Pound);
    machine.vend("D4").unwrap();
    assert_eq!(machine.refund(), None);
    assert_eq!(machine.balance(), 28);
}

#[test]
fn refunding_an_empty_balance_gives_no_coins() {
    let mut machine = Machine::new();
    assert_eq!(machine.refund(), Some(vec![]));
}
