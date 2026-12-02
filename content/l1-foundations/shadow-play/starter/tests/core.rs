use l1_shadow_play::{altitude_after, days_on_target, marker_posts, total_steps, trail_sign};

#[test]
fn total_steps_adds_up_the_week() {
    assert_eq!(
        total_steps([4_000, 12_500, 0, 8_250, 9_000, 21_000, 3_250]),
        58_000
    );
    assert_eq!(total_steps([0; 7]), 0);
}

#[test]
fn altitude_after_climbs_then_drops() {
    assert_eq!(altitude_after(200, 650, 100), 750);
    assert_eq!(altitude_after(0, 0, 0), 0);
}

#[test]
fn trail_sign_is_the_name_in_capitals_then_the_distance() {
    assert_eq!(trail_sign("Tarn Hows", 3), "TARN HOWS 3km");
    assert_eq!(
        trail_sign("old man of coniston", 12),
        "OLD MAN OF CONISTON 12km"
    );
}

#[test]
fn marker_posts_count_down_to_one() {
    assert_eq!(marker_posts(3), vec![3, 2, 1]);
    assert_eq!(marker_posts(1), vec![1]);
}

#[test]
fn marker_posts_for_a_zero_km_trail_is_empty() {
    assert_eq!(marker_posts(0), Vec::<u32>::new());
}

#[test]
fn days_on_target_counts_every_day_that_reaches_the_target() {
    let week = [4_000, 12_500, 0, 8_250, 10_000, 21_000, 3_250];
    assert_eq!(days_on_target(week, 10_000), 3);
    assert_eq!(days_on_target(week, 1), 6);
}

#[test]
fn days_on_target_is_zero_when_no_day_gets_there() {
    assert_eq!(days_on_target([500; 7], 10_000), 0);
}
