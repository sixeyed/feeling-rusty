use l1_weather_station::{
    compass_point, dry_days, is_frost, to_degrees, COMPASS_POINTS, DRY_DAY_LIMIT_MM, FROST_POINT,
    FULL_CIRCLE, TENTHS_PER_DEGREE,
};

#[test]
fn constants_have_the_values_the_code_used_before() {
    assert_eq!(FROST_POINT, 0);
    assert_eq!(TENTHS_PER_DEGREE, 10.0);
    assert_eq!(DRY_DAY_LIMIT_MM, 0.2);
    assert_eq!(FULL_CIRCLE, 360);
}

#[test]
fn frost_starts_just_below_the_frost_point() {
    assert!(is_frost(FROST_POINT - 1));
    assert!(!is_frost(FROST_POINT));
}

#[test]
fn one_degree_is_tenths_per_degree_tenths() {
    assert_eq!(to_degrees(TENTHS_PER_DEGREE as i32), 1.0);
}

#[test]
fn the_dry_day_limit_itself_is_not_dry() {
    assert_eq!(dry_days(&[DRY_DAY_LIMIT_MM]), 0);
    assert_eq!(dry_days(&[DRY_DAY_LIMIT_MM / 2.0]), 1);
}

#[test]
fn compass_table_is_a_static_with_eight_points_clockwise_from_north() {
    let table: &'static [&'static str; 8] = &COMPASS_POINTS;
    assert_eq!(table[0], "N");
    assert_eq!(table[2], "E");
    assert_eq!(table[7], "NW");
}

#[test]
fn compass_point_reads_from_the_table() {
    let sector = FULL_CIRCLE / COMPASS_POINTS.len() as u32;
    let mut index = 0;
    while index < COMPASS_POINTS.len() {
        let degrees = sector * index as u32;
        assert_eq!(compass_point(degrees), COMPASS_POINTS[index], "{degrees}");
        index += 1;
    }
    assert_eq!(compass_point(FULL_CIRCLE), COMPASS_POINTS[0]);
}
