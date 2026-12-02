use l1_weather_station::{highest, lowest, mean, spread, summary};

#[test]
fn lowest_works_for_readings_far_above_the_old_sentinel() {
    // Air pressure in pascals.
    assert_eq!(lowest(&[101_325, 100_870, 102_010]), 100_870);
    assert_eq!(lowest(&[i32::MAX]), i32::MAX);
}

#[test]
fn highest_works_for_readings_far_below_the_old_sentinel() {
    // A freezer probe in thousandths of a degree.
    assert_eq!(highest(&[-18_250, -21_000, -17_900]), -17_900);
    assert_eq!(highest(&[i32::MIN]), i32::MIN);
}

#[test]
fn no_readings_gives_the_limits_of_the_type() {
    assert_eq!(lowest(&[]), i32::MAX);
    assert_eq!(highest(&[]), i32::MIN);
}

#[test]
fn spread_has_room_for_the_widest_gap() {
    // Widened to u64 here so the numbers can be compared whatever type `spread` returns.
    assert_eq!(spread(&[-15, 30, 85]) as u64, 100);
    assert_eq!(spread(&[i32::MIN, i32::MAX]) as u64, 4_294_967_295);
    assert_eq!(
        spread(&[-2_000_000_000, 2_000_000_000]) as u64,
        4_000_000_000
    );
    assert_eq!(spread(&[42]) as u64, 0);
    assert_eq!(spread(&[]) as u64, 0, "no readings, no gap");
}

#[test]
fn mean_of_no_readings_is_nan() {
    assert!(mean(&[]).is_nan());
}

#[test]
fn mean_does_not_overflow_while_adding_up() {
    assert_eq!(mean(&[i32::MAX, i32::MAX]), i32::MAX as f64);
    assert_eq!(mean(&[i32::MIN, i32::MIN, i32::MIN]), i32::MIN as f64);
    assert_eq!(mean(&[i32::MIN, i32::MAX]), -0.5);
}

#[test]
fn summary_of_no_readings_says_so() {
    assert_eq!(summary(&[]), "no readings");
    assert_eq!(
        summary(&[-15, 30, 85]),
        "3 readings: low -1.5C, high 8.5C, mean 3.3C, frosts 1"
    );
}
