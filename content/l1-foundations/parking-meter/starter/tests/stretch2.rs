use l1_parking_meter::top_up;

#[test]
fn adds_bought_minutes_to_the_time_remaining() {
    assert_eq!(top_up(30, 45), 75);
    assert_eq!(top_up(0, 0), 0);
}

#[test]
fn can_fill_the_display_exactly() {
    assert_eq!(top_up(65_000, 535), 65_535);
}

#[test]
fn stops_at_the_display_maximum_instead_of_wrapping() {
    assert_eq!(top_up(65_000, 1_000), u16::MAX);
    assert_eq!(top_up(u16::MAX, 1), u16::MAX);
}

#[test]
fn buying_more_than_the_display_holds_gives_the_maximum() {
    // 70_000 squeezed into a u16 with `as` would be 4_464
    assert_eq!(top_up(10, 70_000), u16::MAX);
    assert_eq!(top_up(0, u32::MAX), u16::MAX);
}

#[test]
fn buying_exactly_one_more_than_the_maximum_is_not_zero() {
    assert_eq!(top_up(0, 65_536), u16::MAX);
    assert_eq!(top_up(5, 65_536), u16::MAX);
}
