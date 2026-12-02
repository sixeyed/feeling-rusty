use l1_elevator::{direction, floor_label, travel_seconds};

#[test]
fn direction_is_up_down_or_already_there() {
    assert_eq!(direction(2, 7), 1, "2 to 7 is up");
    assert_eq!(direction(7, 2), -1, "7 to 2 is down");
    assert_eq!(direction(-1, 0), 1, "basement to ground is up");
    assert_eq!(direction(4, 4), 0, "4 to 4 is no move at all");
}

#[test]
fn labels_ground_as_g_and_ordinary_floors_by_number() {
    assert_eq!(floor_label(0, 20), "G");
    assert_eq!(floor_label(1, 20), "1");
    assert_eq!(floor_label(19, 20), "19");
}

#[test]
fn labels_basements_with_a_b() {
    assert_eq!(floor_label(-1, 20), "B1");
    assert_eq!(floor_label(-3, 20), "B3");
}

#[test]
fn labels_the_top_floor_as_the_penthouse() {
    assert_eq!(floor_label(20, 20), "PH");
    assert_eq!(floor_label(6, 6), "PH");
    assert_eq!(floor_label(6, 20), "6", "6 is only PH when it is the top");
}

#[test]
fn labels_floors_above_the_top_with_a_question_mark() {
    assert_eq!(floor_label(21, 20), "?");
    assert_eq!(floor_label(7, 6), "?");
}

#[test]
fn short_trips_take_two_seconds_a_floor() {
    assert_eq!(travel_seconds(3, 3), 0);
    assert_eq!(travel_seconds(0, 1), 2);
    assert_eq!(travel_seconds(0, 5), 10);
}

#[test]
fn long_trips_speed_up_after_five_floors_in_either_direction() {
    assert_eq!(travel_seconds(0, 6), 11);
    assert_eq!(travel_seconds(0, 20), 25);
    assert_eq!(travel_seconds(20, 0), 25, "down takes as long as up");
    assert_eq!(travel_seconds(-2, 20), 27);
}
