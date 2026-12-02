use l1_elevator::next_stop;

const SHAFT: (i32, i32) = (-2, 10);

#[test]
fn going_up_stops_at_the_nearest_request_above() {
    assert_eq!(next_stop(2, 1, &[9, 4, 6], SHAFT), 4);
}

#[test]
fn going_down_stops_at_the_nearest_request_below() {
    assert_eq!(next_stop(5, -1, &[0, 3, -2], SHAFT), 3);
    assert_eq!(next_stop(0, -1, &[-2], SHAFT), -2);
}

#[test]
fn requests_behind_the_lift_are_ignored() {
    assert_eq!(next_stop(5, 1, &[1, 3, 8], SHAFT), 8);
    assert_eq!(next_stop(5, -1, &[6, 9, 1], SHAFT), 1);
}

#[test]
fn a_request_for_the_current_floor_does_not_count() {
    assert_eq!(next_stop(4, 1, &[4, 7], SHAFT), 7);
}

#[test]
fn the_ends_of_the_shaft_can_be_stops() {
    assert_eq!(next_stop(8, 1, &[10], SHAFT), 10);
    assert_eq!(next_stop(-1, -1, &[-2], SHAFT), -2);
}

#[test]
fn stays_put_when_nothing_is_requested_ahead() {
    assert_eq!(next_stop(5, 1, &[1, 2], SHAFT), 5);
    assert_eq!(next_stop(5, -1, &[], SHAFT), 5);
    assert_eq!(next_stop(10, 1, &[3], SHAFT), 10, "already at the top");
}
