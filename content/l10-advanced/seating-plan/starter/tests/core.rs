use l10_seating_plan::{BookingError, Plan, Seat};

fn free(number: usize) -> Seat {
    Seat {
        number,
        booked: false,
    }
}

#[test]
fn a_new_plan_is_a_grid_of_free_seats_numbered_from_one() {
    let plan: Plan<3, 4> = Plan::new();
    let grid: &[[Seat; 4]; 3] = plan.grid();
    let row = [free(1), free(2), free(3), free(4)];
    assert_eq!(grid, &[row, row, row]);
    assert_eq!(plan.free_seats(), 12);
}

#[test]
fn booking_a_seat_sells_that_seat_and_no_other() {
    let mut plan: Plan<2, 5> = Plan::new();
    assert_eq!(plan.book(2, 3), Ok(()));
    assert_eq!(
        plan.seat(2, 3),
        Some(Seat {
            number: 3,
            booked: true
        })
    );
    assert_eq!(
        plan.seat(1, 3),
        Some(free(3)),
        "row 1 seat 3 is a different seat"
    );
    assert_eq!(
        plan.seat(2, 2),
        Some(free(2)),
        "seat 2 in row 2 is a different seat"
    );
    assert!(
        plan.grid()[1][2].booked,
        "rows and seats count from 1, so row 2 seat 3 is grid()[1][2]"
    );
    assert_eq!(plan.free_seats(), 9);
}

#[test]
fn a_seat_sold_once_cannot_be_sold_again() {
    let mut plan: Plan<2, 2> = Plan::new();
    assert_eq!(plan.book(1, 1), Ok(()));
    assert_eq!(plan.book(1, 1), Err(BookingError::AlreadyBooked));
    assert_eq!(plan.free_seats(), 3);
}

#[test]
fn rows_and_seats_count_from_one_and_stop_at_the_edge_of_the_plan() {
    let mut plan: Plan<3, 4> = Plan::new();
    for (row, number) in [
        (0, 1),
        (1, 0),
        (4, 1),
        (1, 5),
        (3, 5),
        (4, 4),
        (usize::MAX, 1),
    ] {
        assert_eq!(plan.seat(row, number), None, "row {row} seat {number}");
        assert_eq!(
            plan.book(row, number),
            Err(BookingError::NoSuchSeat),
            "row {row} seat {number}"
        );
    }
    assert_eq!(
        plan.book(3, 4),
        Ok(()),
        "row 3 seat 4 is the last seat in the plan"
    );
    assert_eq!(plan.free_seats(), 11);
}

#[test]
fn a_plan_is_plain_data_so_it_copies() {
    let mut plan: Plan<2, 3> = Plan::new();
    let before = plan;
    plan.book(1, 2).unwrap();
    assert_eq!(
        before.free_seats(),
        6,
        "the copy taken before the booking is unchanged"
    );
    assert_eq!(plan.free_seats(), 5);
    assert_ne!(before, plan);
}

#[test]
fn merging_books_every_seat_the_other_plan_sold() {
    let mut box_office: Plan<2, 4> = Plan::new();
    let mut online: Plan<2, 4> = Plan::new();
    box_office.book(1, 1).unwrap();
    online.book(1, 1).unwrap();
    online.book(2, 4).unwrap();
    box_office.merge(&online);
    assert_eq!(box_office.free_seats(), 6);
    assert!(box_office.seat(2, 4).unwrap().booked);
    assert_eq!(
        online.free_seats(),
        6,
        "merge leaves the other plan as it was"
    );
    box_office.merge(&Plan::new());
    assert_eq!(
        box_office.free_seats(),
        6,
        "merging an empty plan frees nothing"
    );
}
