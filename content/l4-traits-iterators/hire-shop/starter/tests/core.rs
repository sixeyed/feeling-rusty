use l4_hire_shop::{Drill, Hire, Ladder};

/// Works for anything that can be hired, whatever its type.
fn rate_of<T: Hire>(item: &T) -> u32 {
    item.daily_rate()
}

#[test]
fn a_short_ladder_is_8_pounds_a_day() {
    assert_eq!(Ladder { length_m: 2 }.daily_rate(), 8);
    assert_eq!(Ladder { length_m: 3 }.daily_rate(), 8);
}

#[test]
fn a_ladder_of_4_to_6_metres_is_12_pounds_a_day() {
    assert_eq!(Ladder { length_m: 4 }.daily_rate(), 12);
    assert_eq!(Ladder { length_m: 6 }.daily_rate(), 12);
}

#[test]
fn a_ladder_over_6_metres_is_18_pounds_a_day() {
    assert_eq!(Ladder { length_m: 7 }.daily_rate(), 18);
    assert_eq!(Ladder { length_m: 12 }.daily_rate(), 18);
}

#[test]
fn a_plain_drill_is_9_pounds_a_day() {
    assert_eq!(Drill { hammer: false }.daily_rate(), 9);
}

#[test]
fn a_hammer_drill_is_14_pounds_a_day() {
    assert_eq!(Drill { hammer: true }.daily_rate(), 14);
}

#[test]
fn ladders_and_drills_can_both_be_passed_where_anything_hireable_is_wanted() {
    assert_eq!(rate_of(&Ladder { length_m: 5 }), 12);
    assert_eq!(rate_of(&Drill { hammer: true }), 14);
}
