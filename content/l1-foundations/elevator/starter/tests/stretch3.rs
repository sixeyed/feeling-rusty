use l1_elevator::sweep;

#[test]
fn serves_requests_above_in_floor_order_on_the_way_up() {
    let (served, _) = sweep(0, &[5, 2, 8], (0, 10));
    assert_eq!(served, vec![2, 5, 8]);
}

#[test]
fn parks_the_moment_the_last_request_is_served() {
    // Floor 8 is the last request: the lift must not carry on to floor 10.
    let (_, travelled) = sweep(0, &[5, 2, 8], (0, 10));
    assert_eq!(travelled, 8);
}

#[test]
fn turns_round_at_the_top_to_serve_requests_below() {
    // 5 up to 10 is five floors, 10 down to 2 is eight more.
    assert_eq!(sweep(5, &[7, 2], (0, 10)), (vec![7, 2], 13));
}

#[test]
fn reaches_the_basement_on_the_way_down() {
    assert_eq!(sweep(1, &[-2, 0], (-2, 3)), (vec![0, -2], 7));
}

#[test]
fn a_request_for_the_starting_floor_is_served_without_moving() {
    assert_eq!(sweep(3, &[3], (0, 10)), (vec![3], 0));
    assert_eq!(sweep(3, &[3, 4], (0, 10)), (vec![3, 4], 1));
}

#[test]
fn no_requests_means_no_travel() {
    assert_eq!(sweep(4, &[], (0, 10)), (vec![], 0));
}

#[test]
fn floors_are_not_served_twice_on_the_way_back_down() {
    // The lift passes 6 again on its way down to 1.
    assert_eq!(sweep(4, &[6, 1], (0, 8)), (vec![6, 1], 11));
}
