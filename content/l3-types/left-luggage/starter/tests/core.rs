use l3_left_luggage::{first_free, Locker, Suitcase};

fn suitcase(owner: &str, weight_kg: u32) -> Suitcase {
    Suitcase {
        weight_kg,
        owner: owner.to_string(),
    }
}

#[test]
fn a_new_locker_is_empty_and_knows_its_number() {
    let locker: Locker<Suitcase> = Locker::new(7);
    assert_eq!(locker.number(), 7);
    assert!(locker.is_empty());
    assert_eq!(locker.peek(), None);
}

#[test]
fn a_stored_suitcase_can_be_looked_at_then_collected() {
    let mut locker = Locker::new(1);
    assert_eq!(locker.store(suitcase("Asha", 18)), Ok(()));
    assert!(!locker.is_empty());
    assert_eq!(locker.peek(), Some(&suitcase("Asha", 18)));
    assert_eq!(locker.collect(), Some(suitcase("Asha", 18)));
    assert!(locker.is_empty());
    assert_eq!(locker.collect(), None);
}

#[test]
fn a_full_locker_hands_the_new_item_back() {
    let mut locker = Locker::new(1);
    locker.store(suitcase("Asha", 18)).unwrap();
    assert_eq!(locker.store(suitcase("Ben", 23)), Err(suitcase("Ben", 23)));
    assert_eq!(locker.peek(), Some(&suitcase("Asha", 18)));
}

#[test]
fn a_locker_can_hold_things_that_are_not_suitcases() {
    let mut umbrellas: Locker<String> = Locker::new(2);
    umbrellas.store(String::from("green umbrella")).unwrap();
    assert_eq!(umbrellas.collect(), Some(String::from("green umbrella")));

    let mut crates: Locker<u32> = Locker::new(3);
    crates.store(40).unwrap();
    assert_eq!(crates.store(12), Err(12));
    assert_eq!(crates.peek(), Some(&40));
}

#[test]
fn first_free_finds_the_first_empty_locker() {
    let mut row: Vec<Locker<String>> = Vec::new();
    for number in 1..=4 {
        row.push(Locker::new(number));
    }
    assert_eq!(first_free(&row), Some(1));
    row[0].store(String::from("bike helmet")).unwrap();
    row[2].store(String::from("guitar")).unwrap();
    assert_eq!(first_free(&row), Some(2));
}

#[test]
fn first_free_is_none_when_every_locker_is_in_use() {
    let mut row = vec![Locker::new(1), Locker::new(2)];
    row[0].store(suitcase("Asha", 18)).unwrap();
    row[1].store(suitcase("Ben", 23)).unwrap();
    assert_eq!(first_free(&row), None);
    let nothing: Vec<Locker<Suitcase>> = Vec::new();
    assert_eq!(first_free(&nothing), None);
}
