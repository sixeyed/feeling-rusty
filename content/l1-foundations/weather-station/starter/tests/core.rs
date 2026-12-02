use l1_weather_station::{
    compass_point, dry_days, frost_count, highest, is_frost, lowest, mean, spread, summary,
    to_degrees,
};

/// A week of temperatures in tenths of a degree.
fn week() -> Vec<i32> {
    vec![-15, 30, 85, 210, 120, -5, 60]
}

/// A week of rainfall in millimetres.
fn rain() -> Vec<f64> {
    vec![0.0, 4.2, 0.1, 0.2, 12.5, 0.0, 0.19]
}

#[test]
fn finds_the_lowest_and_highest_reading() {
    assert_eq!(lowest(&week()), -15);
    assert_eq!(highest(&week()), 210);
    assert_eq!(spread(&week()), 225);
}

#[test]
fn mean_is_a_float_in_the_same_unit_as_the_readings() {
    let warm: Vec<i32> = vec![100, 105];
    assert_eq!(mean(&warm), 102.5);
    let around_zero: Vec<i32> = vec![-30, 10, 20];
    assert_eq!(mean(&around_zero), 0.0);
}

#[test]
fn frost_means_below_zero() {
    assert!(is_frost(-1));
    assert!(!is_frost(0), "exactly zero is not a frost");
    assert!(!is_frost(35));
    assert_eq!(frost_count(&week()), 2);
}

#[test]
fn converts_tenths_to_degrees() {
    assert_eq!(to_degrees(215), 21.5);
    assert_eq!(to_degrees(-5), -0.5);
    assert_eq!(to_degrees(0), 0.0);
}

#[test]
fn a_dry_day_has_less_than_a_fifth_of_a_millimetre() {
    assert_eq!(dry_days(&rain()), 4, "0.0, 0.1, 0.0 and 0.19 are dry");
}

#[test]
fn wind_direction_snaps_to_the_nearest_compass_point() {
    assert_eq!(compass_point(0), "N");
    assert_eq!(compass_point(90), "E");
    assert_eq!(compass_point(225), "SW");
    assert_eq!(compass_point(22), "N", "22 is nearer to 0 than to 45");
    assert_eq!(compass_point(23), "NE", "23 is nearer to 45 than to 0");
    assert_eq!(compass_point(350), "N", "the top of the dial wraps round");
    assert_eq!(compass_point(405), "NE", "405 is once round plus 45");
}

#[test]
fn summary_reports_the_week_in_degrees() {
    assert_eq!(
        summary(&week()),
        "7 readings: low -1.5C, high 21.0C, mean 6.9C, frosts 2"
    );
}
