use l10_leaky_tap::history::History;

#[test]
fn finds_the_latest_reading_above_a_level() {
    let history = History::new(vec![0, 7, 0, 9, 1]);
    assert_eq!(history.last_above(5), Some(3));
}

#[test]
fn the_oldest_reading_can_be_the_one() {
    let history = History::new(vec![9, 0, 0]);
    assert_eq!(history.last_above(5), Some(0));
}

#[test]
fn nothing_above_the_level_is_none() {
    let history = History::new(vec![1, 2, 1]);
    assert_eq!(history.last_above(5), None);
}

#[test]
fn an_empty_history_has_nothing_above_anything() {
    assert_eq!(History::new(Vec::new()).last_above(0), None);
}

#[test]
fn swaps_two_readings() {
    let mut history = History::new(vec![1, 2, 3]);
    history.swap(0, 2);
    assert_eq!(history.litres(), [3, 2, 1]);
}

#[test]
fn swapping_a_reading_with_itself_changes_nothing() {
    let mut history = History::new(vec![1, 2, 3]);
    history.swap(1, 1);
    assert_eq!(history.litres(), [1, 2, 3]);
}

#[test]
#[should_panic(expected = "can't swap 1 and 3 in a history of 3 readings")]
fn swapping_past_the_end_panics() {
    History::new(vec![1, 2, 3]).swap(1, 3);
}
