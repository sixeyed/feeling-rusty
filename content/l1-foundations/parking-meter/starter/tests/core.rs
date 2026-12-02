use l1_parking_meter::{coin_total, hours_and_minutes, minutes_bought};

#[test]
fn adds_up_a_handful_of_coins() {
    assert_eq!(coin_total(&[20, 50, 5, 5]), 80);
}

#[test]
fn no_coins_is_zero_pence() {
    assert_eq!(coin_total(&[]), 0);
}

#[test]
fn coin_total_can_go_past_255_pence() {
    assert_eq!(coin_total(&[200, 200, 100, 50]), 550);
}

#[test]
fn a_pound_buys_fifty_minutes_at_120p_an_hour() {
    assert_eq!(minutes_bought(100, 120), 50);
}

#[test]
fn part_minutes_are_rounded_down() {
    // 25p at 120p an hour is 12.5 minutes
    assert_eq!(minutes_bought(25, 120), 12);
    assert_eq!(minutes_bought(1, 120), 0);
}

#[test]
fn less_than_an_hour_of_money_still_buys_time() {
    assert_eq!(minutes_bought(90, 120), 45);
    assert_eq!(minutes_bought(300, 120), 150);
}

#[test]
fn splits_minutes_into_hours_and_minutes() {
    assert_eq!(hours_and_minutes(135), (2, 15));
    assert_eq!(hours_and_minutes(60), (1, 0));
    assert_eq!(hours_and_minutes(59), (0, 59));
    assert_eq!(hours_and_minutes(0), (0, 0));
}
