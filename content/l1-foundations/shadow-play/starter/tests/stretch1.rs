use l1_shadow_play::stretch1::{
    letters_to_carve, pace, round_trip_km, tidy_distance, total_metres,
};

#[test]
fn letters_to_carve_ignores_spaces_round_the_name() {
    assert_eq!(letters_to_carve("  Cat Bells "), 9);
    assert_eq!(letters_to_carve("Scafell"), 7);
    assert_eq!(letters_to_carve("   "), 0);
}

#[test]
fn round_trip_doubles_the_typed_distance() {
    assert_eq!(round_trip_km("12"), 24);
    assert_eq!(round_trip_km(" 7 "), 14);
}

#[test]
fn round_trip_counts_anything_but_a_whole_number_as_zero() {
    assert_eq!(round_trip_km("miles"), 0);
    assert_eq!(round_trip_km("-5"), 0);
    assert_eq!(round_trip_km(""), 0);
}

#[test]
fn round_trip_stops_at_u32_max_instead_of_overflowing() {
    assert_eq!(round_trip_km("4000000000"), u32::MAX);
}

#[test]
fn tidy_distance_keeps_fractions_and_drops_spare_zeros() {
    assert_eq!(tidy_distance(" 7.50 "), "7.5 km");
    assert_eq!(tidy_distance("12"), "12 km");
    assert_eq!(tidy_distance("far"), "0 km");
}

#[test]
fn pace_is_minutes_divided_by_kilometres() {
    assert_eq!(pace(90, 7.5), 12.0);
    assert_eq!(pace(45, 6.0), 7.5);
}

#[test]
fn total_metres_can_pass_four_billion() {
    assert_eq!(total_metres(3, 400), 1_200);
    assert_eq!(total_metres(200, 40_000_000), 8_000_000_000);
}
