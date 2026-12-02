use l2_trail_profile::{ascent, descent, section};

fn trail() -> Vec<i32> {
    vec![310, 340, 420, 400, 515, 480, 515, 290]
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
fn section_is_a_window_onto_the_callers_readings() {
    let profile = trail();
    let middle = section(&profile, 2, 5);
    assert_eq!(middle, [420, 400, 515]);
    assert_window(middle, &profile, 2, 5);
    assert_window(section(&profile, 0, 8), &profile, 0, 8);
}

#[test]
fn section_pulls_an_end_past_the_trail_back_to_the_end() {
    let profile = trail();
    let tail = section(&profile, 6, 100);
    assert_eq!(tail, [515, 290]);
    assert_window(tail, &profile, 6, 8);
}

#[test]
fn section_is_empty_when_there_is_nothing_between_start_and_end() {
    let profile = trail();
    assert!(section(&profile, 3, 3).is_empty());
    assert!(section(&profile, 5, 2).is_empty());
    assert!(section(&profile, 9, 12).is_empty());
    assert!(section(&[], 0, 4).is_empty());
}

#[test]
fn ascent_runs_from_the_start_to_the_first_highest_reading() {
    let profile = trail();
    let up = ascent(&profile);
    assert_eq!(up, [310, 340, 420, 400, 515]);
    assert_window(up, &profile, 0, 5);
}

#[test]
fn descent_runs_from_the_summit_to_the_end() {
    let profile = trail();
    let down = descent(&profile);
    assert_eq!(down, [515, 480, 515, 290]);
    assert_window(down, &profile, 4, 8);
}

#[test]
fn ascent_and_descent_share_the_one_summit_reading() {
    let profile = trail();
    let up = ascent(&profile);
    let down = descent(&profile);
    assert_eq!(up.len() + down.len(), profile.len() + 1);
    assert!(
        std::ptr::eq(&up[up.len() - 1], &down[0]),
        "both views should end and start on the very same reading in memory"
    );
}

#[test]
fn an_empty_trail_has_an_empty_ascent_and_descent() {
    assert!(ascent(&[]).is_empty());
    assert!(descent(&[]).is_empty());
    assert_eq!(ascent(&[250]), [250]);
    assert_eq!(descent(&[250]), [250]);
}
