use std::rc::Rc;

use l10_leaky_tap::fill::{day_from, fill};

#[test]
fn fills_the_array_in_order() {
    let words = ["tap", "sink", "bath"].map(String::from);
    assert_eq!(fill::<String, 3>(words.clone()), Some(words));
}

#[test]
fn leaves_the_rest_in_the_iterator() {
    let mut readings = 1..=10;
    assert_eq!(fill::<u32, 4>(&mut readings), Some([1, 2, 3, 4]));
    assert_eq!(readings.next(), Some(5));
}

#[test]
fn too_few_items_is_none() {
    assert_eq!(fill::<u32, 4>([1, 2]), None);
}

#[test]
fn too_few_items_drops_the_ones_already_taken() {
    let reading = Rc::new(7);
    let taken = vec![Rc::clone(&reading), Rc::clone(&reading)];
    assert_eq!(fill::<Rc<u32>, 4>(taken), None);
    assert_eq!(
        Rc::strong_count(&reading),
        1,
        "the two items fill took should have been dropped when it gave up"
    );
}

#[test]
fn a_full_array_owns_its_items_and_drops_them_once() {
    let reading = Rc::new(7);
    let array =
        fill::<Rc<u32>, 3>(vec![Rc::clone(&reading); 3]).expect("three items for three slots");
    assert_eq!(Rc::strong_count(&reading), 4);
    drop(array);
    assert_eq!(Rc::strong_count(&reading), 1);
}

#[test]
fn an_array_with_no_slots_takes_nothing() {
    let mut readings = 1..=3;
    assert_eq!(fill::<u32, 0>(&mut readings), Some([]));
    assert_eq!(readings.next(), Some(1));
}

#[test]
fn a_day_needs_all_24_readings() {
    let day = day_from(0..24).expect("24 readings make a day");
    assert_eq!(day.litres(23), Some(23));
    assert_eq!(day_from(0..23), None);
}
