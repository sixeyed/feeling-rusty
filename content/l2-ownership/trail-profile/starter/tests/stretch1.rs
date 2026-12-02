use l2_trail_profile::{climbs, longest_climb};

fn trail() -> Vec<i32> {
    vec![310, 340, 420, 400, 515, 480, 490, 500, 530, 290]
}

/// Checks that `view` is `whole[start..end]` itself, not a copy of it.
fn assert_window(view: &[i32], whole: &[i32], start: usize, end: usize) {
    assert_eq!(view, &whole[start..end]);
    assert_eq!(
        view.as_ptr(),
        whole[start..].as_ptr(),
        "right readings, but they are not the caller's own readings"
    );
}

#[test]
fn climbs_finds_every_rising_run_as_a_view_in_walking_order() {
    let profile = trail();
    let found = climbs(&profile);
    assert_eq!(found.len(), 3);
    assert_eq!(found[0], [310, 340, 420]);
    assert_eq!(found[1], [400, 515]);
    assert_eq!(found[2], [480, 490, 500, 530]);
    assert_window(found[0], &profile, 0, 3);
    assert_window(found[1], &profile, 3, 5);
    assert_window(found[2], &profile, 5, 9);
}

#[test]
fn a_level_stretch_ends_one_climb_and_can_start_the_next() {
    let profile = vec![100, 200, 200, 300];
    let found = climbs(&profile);
    assert_eq!(found.len(), 2);
    assert_window(found[0], &profile, 0, 2);
    assert_window(found[1], &profile, 2, 4);
}

#[test]
fn a_climb_that_reaches_the_end_of_the_trail_counts() {
    let profile = vec![50, 40, 60, 70];
    let found = climbs(&profile);
    assert_eq!(found.len(), 1);
    assert_window(found[0], &profile, 1, 4);
}

#[test]
fn a_trail_that_never_rises_has_no_climbs() {
    assert!(climbs(&[]).is_empty());
    assert!(climbs(&[700]).is_empty());
    assert!(climbs(&[90, 80, 80, 10]).is_empty());
}

#[test]
fn longest_climb_is_the_one_with_the_most_readings() {
    let profile = trail();
    let longest = longest_climb(&profile);
    assert_eq!(longest, [480, 490, 500, 530]);
    assert_window(longest, &profile, 5, 9);
}

#[test]
fn longest_climb_prefers_the_earliest_when_lengths_are_equal() {
    let profile = vec![10, 20, 30, 0, 500, 900];
    assert_window(longest_climb(&profile), &profile, 0, 3);
}

#[test]
fn longest_climb_is_empty_when_the_trail_never_rises() {
    assert!(longest_climb(&[]).is_empty());
    assert!(longest_climb(&[90, 80, 80, 10]).is_empty());
}
