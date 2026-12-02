use l1_parking_meter::{balance, fine_pence};

#[test]
fn balance_is_positive_while_time_remains() {
    assert_eq!(balance(60, 45), 15);
    assert_eq!(balance(60, 60), 0);
}

#[test]
fn balance_is_negative_after_overstaying() {
    assert_eq!(balance(45, 60), -15);
}

#[test]
fn balance_copes_with_the_extremes_of_u16() {
    assert_eq!(balance(u16::MAX, 0), 65_535);
    assert_eq!(balance(0, u16::MAX), -65_535);
}

#[test]
fn no_fine_while_time_remains() {
    assert_eq!(fine_pence(15), 0);
    assert_eq!(fine_pence(0), 0);
    assert_eq!(fine_pence(i32::MAX), 0);
}

#[test]
fn fine_is_20p_for_each_minute_overstayed() {
    assert_eq!(fine_pence(-1), 20);
    assert_eq!(fine_pence(-15), 300);
}

#[test]
fn fine_for_the_most_negative_balance_is_capped_at_u32_max() {
    assert_eq!(fine_pence(i32::MIN), u32::MAX);
    assert_eq!(fine_pence(-300_000_000), u32::MAX);
}
