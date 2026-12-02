use l1_parking_meter::checked_minutes;

#[test]
fn ordinary_amounts_give_some_minutes() {
    assert_eq!(checked_minutes(100, 120), Some(50));
    assert_eq!(checked_minutes(25, 120), Some(12));
}

#[test]
fn no_money_is_some_zero_not_none() {
    assert_eq!(checked_minutes(0, 120), Some(0));
}

#[test]
fn a_rate_of_zero_gives_none() {
    assert_eq!(checked_minutes(100, 0), None);
    assert_eq!(checked_minutes(0, 0), None);
}

#[test]
fn a_huge_amount_gives_none_instead_of_overflowing() {
    assert_eq!(checked_minutes(u32::MAX, 120), None);
    assert_eq!(checked_minutes(100_000_000, 1), None);
}

#[test]
fn the_biggest_amount_that_still_fits_is_accepted() {
    // 71_582_788 * 60 is just under u32::MAX; one more penny goes over
    assert_eq!(checked_minutes(71_582_788, 60), Some(71_582_788));
    assert_eq!(checked_minutes(71_582_789, 60), None);
}
