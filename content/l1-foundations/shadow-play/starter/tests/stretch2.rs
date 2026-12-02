use l1_shadow_play::stretch2::{grade, hours_needed, snacks, water_litres};

#[test]
fn hours_needed_adds_distance_time_and_climbing_time() {
    assert_eq!(hours_needed(10, 600), 3);
    assert_eq!(hours_needed(23, 1_500), 6);
    assert_eq!(hours_needed(4, 0), 0);
}

#[test]
fn grade_is_a_below_300_metres() {
    assert_eq!(grade(0), 'A');
    assert_eq!(grade(299), 'A');
}

#[test]
fn grade_is_b_from_300_up_to_800_metres() {
    assert_eq!(grade(300), 'B');
    assert_eq!(grade(799), 'B');
}

#[test]
fn grade_is_c_from_800_metres() {
    assert_eq!(grade(800), 'C');
    assert_eq!(grade(3_000), 'C');
}

#[test]
fn water_is_half_a_litre_an_hour_on_a_cool_day() {
    assert_eq!(water_litres(4, false), 2.0);
    assert_eq!(water_litres(0, false), 0.0);
}

#[test]
fn water_has_an_extra_litre_on_a_hot_day() {
    assert_eq!(water_litres(4, true), 3.0);
    assert_eq!(water_litres(5, true), 3.5);
}

#[test]
fn snacks_are_bars_plus_fruit_for_every_walker() {
    assert_eq!(snacks(4, 6), 16);
    assert_eq!(snacks(3, 1), 3);
    assert_eq!(snacks(0, 8), 0);
}
