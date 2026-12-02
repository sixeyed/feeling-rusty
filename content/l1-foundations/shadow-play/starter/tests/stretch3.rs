use l1_shadow_play::stretch3::{finish_hour, highest_point, party_label, total_climb};

#[test]
fn finish_hour_is_start_plus_hours_on_the_same_day() {
    assert_eq!(finish_hour(9, 3), 12);
    assert_eq!(finish_hour(0, 0), 0);
}

#[test]
fn finish_hour_wraps_past_midnight() {
    assert_eq!(finish_hour(22, 5), 3);
    assert_eq!(finish_hour(20, 4), 0);
}

#[test]
fn party_label_names_solo_and_small_groups() {
    assert_eq!(party_label(1), "1 (solo)");
    assert_eq!(party_label(4), "4 (small group)");
    assert_eq!(party_label(6), "6 (small group)");
}

#[test]
fn party_label_names_large_groups() {
    assert_eq!(party_label(7), "7 (large group)");
    assert_eq!(party_label(40), "40 (large group)");
}

#[test]
fn highest_point_finds_the_biggest_reading_wherever_it_is() {
    assert_eq!(highest_point([120, 450, 300, 978, 610, 200, 90]), 978);
    assert_eq!(highest_point([978, 450, 300, 120, 610, 200, 90]), 978);
    assert_eq!(highest_point([120, 450, 300, 90, 610, 200, 978]), 978);
    assert_eq!(highest_point([0; 7]), 0);
}

#[test]
fn total_climb_adds_up_the_rises_and_ignores_the_drops() {
    // rises of 50, 180 and 150
    assert_eq!(total_climb([100, 150, 120, 300, 300, 250, 400]), 380);
}

#[test]
fn total_climb_does_not_count_the_height_of_the_first_reading() {
    assert_eq!(total_climb([500; 7]), 0);
    assert_eq!(total_climb([900, 800, 700, 600, 500, 400, 300]), 0);
}
