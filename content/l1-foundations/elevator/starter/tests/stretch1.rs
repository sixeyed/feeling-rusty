use l1_elevator::{board, floors_passed};

#[test]
fn going_up_lists_each_floor_up_to_the_destination() {
    assert_eq!(floors_passed(2, 5), vec![3, 4, 5]);
    assert_eq!(floors_passed(-2, 1), vec![-1, 0, 1]);
}

#[test]
fn going_down_lists_the_floors_in_descending_order() {
    assert_eq!(floors_passed(5, 2), vec![4, 3, 2]);
    assert_eq!(floors_passed(1, -1), vec![0, -1]);
}

#[test]
fn staying_put_passes_no_floors() {
    assert_eq!(floors_passed(3, 3), Vec::<i32>::new());
}

#[test]
fn everyone_boards_when_there_is_room() {
    assert_eq!(board(&[70, 85, 60], 400), (3, 215));
}

#[test]
fn a_passenger_who_exactly_fills_the_lift_can_board() {
    assert_eq!(board(&[100, 100, 200], 400), (3, 400));
}

#[test]
fn boarding_stops_at_the_first_passenger_who_does_not_fit() {
    // The last passenger (50) would fit, but nobody jumps the queue.
    assert_eq!(board(&[80, 90, 300, 50], 400), (2, 170));
    assert_eq!(board(&[500, 60], 400), (0, 0));
}

#[test]
fn an_empty_queue_boards_nobody() {
    assert_eq!(board(&[], 400), (0, 0));
}
