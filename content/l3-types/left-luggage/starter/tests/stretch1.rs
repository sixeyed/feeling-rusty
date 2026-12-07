use l3_left_luggage::stretch1::{find, largest, stock_take};
use l3_left_luggage::{Locker, Suitcase};

fn suitcase(owner: &str, weight_kg: u32) -> Suitcase {
    Suitcase {
        weight_kg,
        owner: owner.to_string(),
    }
}

/// Lockers 1 to 4: Asha's 18 kg case, nothing, Ben's 23 kg case, Chidi's 9 kg case.
fn suitcase_row() -> Vec<Locker<Suitcase>> {
    let mut row = Vec::new();
    for number in 1..=4 {
        row.push(Locker::new(number));
    }
    row[0].store(suitcase("Asha", 18)).unwrap();
    row[2].store(suitcase("Ben", 23)).unwrap();
    row[3].store(suitcase("Chidi", 9)).unwrap();
    row
}

/// Lockers 1 to 3: a parcel, nothing, a pram.
fn parcel_row() -> Vec<Locker<String>> {
    let mut row = Vec::new();
    for number in 1..=3 {
        row.push(Locker::new(number));
    }
    row[0].store(String::from("parcel")).unwrap();
    row[2].store(String::from("pram")).unwrap();
    row
}

#[test]
fn find_gives_the_number_of_the_locker_holding_the_item() {
    let row = suitcase_row();
    assert_eq!(find(&row, &suitcase("Ben", 23)), Some(3));
    assert_eq!(find(&parcel_row(), &String::from("pram")), Some(3));
}

#[test]
fn find_is_none_when_no_locker_holds_the_item() {
    let row = suitcase_row();
    assert_eq!(find(&row, &suitcase("Ben", 22)), None);
    assert_eq!(find(&parcel_row(), &String::from("kayak")), None);
}

#[test]
fn largest_suitcase_is_the_heaviest() {
    let row = suitcase_row();
    assert_eq!(largest(&row), Some(&suitcase("Ben", 23)));
}

#[test]
fn largest_works_for_numbers_and_skips_empty_lockers() {
    let mut row: Vec<Locker<u32>> = Vec::new();
    for number in 1..=3 {
        row.push(Locker::new(number));
    }
    assert_eq!(largest(&row), None);
    row[1].store(40).unwrap();
    row[2].store(55).unwrap();
    assert_eq!(largest(&row), Some(&55));
}

#[test]
fn stock_take_copies_every_item_in_locker_order() {
    let row = suitcase_row();
    assert_eq!(
        stock_take(&row),
        vec![
            suitcase("Asha", 18),
            suitcase("Ben", 23),
            suitcase("Chidi", 9)
        ]
    );
    assert_eq!(
        stock_take(&parcel_row()),
        vec![String::from("parcel"), String::from("pram")]
    );
}

#[test]
fn stock_take_leaves_the_lockers_full() {
    let row = suitcase_row();
    stock_take(&row);
    assert_eq!(row[0].peek(), Some(&suitcase("Asha", 18)));
    assert_eq!(count_empty(&row), 1);
}

fn count_empty(row: &[Locker<Suitcase>]) -> usize {
    let mut empty = 0;
    for locker in row {
        if locker.is_empty() {
            empty += 1;
        }
    }
    empty
}
