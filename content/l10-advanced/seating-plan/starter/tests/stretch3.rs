use l10_seating_plan::{Plan, Seat, SeatRow};

/// The seat nearest the middle of a row of any length, left of centre when
/// the row has an even number of seats.
fn middle_seat<const N: usize>(row: &[Seat; N]) -> &Seat {
    &row[(N - 1) / 2]
}

/// The leftmost free seat in the row, or seat 1 if every seat is sold.
fn leftmost_free<const N: usize>(row: &[Seat; N]) -> &Seat {
    let number = row.find_block::<1>().unwrap_or(1);
    &row[number - 1]
}

#[test]
fn a_picker_books_one_seat_in_every_row() {
    let mut plan: Plan<3, 4> = Plan::new();
    assert_eq!(plan.book_with(|row| &row[0]), 3);
    for number in 1..=3 {
        assert!(plan.seat(number, 1).unwrap().booked, "row {number} seat 1");
    }
    assert_eq!(plan.free_seats(), 9);
}

#[test]
fn a_named_function_is_a_picker_for_plans_of_any_size() {
    let mut studio: Plan<2, 5> = Plan::new();
    let mut hall: Plan<4, 8> = Plan::new();
    assert_eq!(studio.book_with(middle_seat), 2);
    assert_eq!(hall.book_with(middle_seat), 4);
    assert!(studio.seat(2, 3).unwrap().booked);
    assert!(hall.seat(4, 4).unwrap().booked);
    assert_eq!(hall.free_seats(), 28);
}

#[test]
fn a_seat_that_is_already_sold_is_not_counted_again() {
    let mut plan: Plan<3, 4> = Plan::new();
    plan.book(2, 4).unwrap();
    assert_eq!(
        plan.book_with(|row| &row[3]),
        2,
        "row 2 seat 4 was sold already"
    );
    assert_eq!(plan.free_seats(), 9);
}

#[test]
fn a_picker_can_look_at_the_whole_row_before_it_chooses() {
    let mut plan: Plan<2, 6> = Plan::new();
    plan.book(1, 1).unwrap();
    plan.book(1, 2).unwrap();
    let booked = plan.book_with(|row| row.iter().find(|seat| !seat.booked).unwrap_or(&row[0]));
    assert_eq!(booked, 2);
    assert!(plan.seat(1, 3).unwrap().booked);
    assert!(plan.seat(2, 1).unwrap().booked);
}

#[test]
fn booking_with_a_picker_again_and_again_fills_each_row_from_the_left() {
    let mut plan: Plan<2, 3> = Plan::new();
    for _ in 0..3 {
        assert_eq!(plan.book_with(leftmost_free), 2);
    }
    assert_eq!(plan.book_with(leftmost_free), 0, "the plan is full");
    assert_eq!(plan.free_seats(), 0);
}
