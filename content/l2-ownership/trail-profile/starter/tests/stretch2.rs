use l2_trail_profile::{add_return_leg, copy_reversed, mirror};

#[test]
fn copy_reversed_writes_the_readings_back_to_front() {
    let from = vec![1, 2, 3];
    let mut to = vec![0, 0, 0];
    copy_reversed(&from, &mut to);
    assert_eq!(to, [3, 2, 1]);
    assert_eq!(from, [1, 2, 3]);
}

#[test]
fn mirror_makes_the_second_half_reflect_the_first() {
    let mut profile = vec![100, 200, 300, 0, 0, 0];
    mirror(&mut profile);
    assert_eq!(profile, [100, 200, 300, 300, 200, 100]);
}

#[test]
fn mirror_leaves_the_middle_reading_of_an_odd_length_alone() {
    let mut profile = vec![1, 2, 9, 7, 7];
    mirror(&mut profile);
    assert_eq!(profile, [1, 2, 9, 2, 1]);
}

#[test]
fn mirror_can_work_on_just_part_of_a_vec() {
    let mut profile = vec![5, 5, 10, 20, 0, 0, 5];
    mirror(&mut profile[2..6]);
    assert_eq!(profile, [5, 5, 10, 20, 20, 10, 5]);
}

#[test]
fn mirror_does_nothing_to_tiny_sections() {
    let mut none: Vec<i32> = Vec::new();
    mirror(&mut none);
    assert!(none.is_empty());

    let mut one = vec![640];
    mirror(&mut one);
    assert_eq!(one, [640]);
}

#[test]
fn add_return_leg_walks_back_down_without_repeating_the_turnaround() {
    let mut profile = vec![310, 420, 515];
    add_return_leg(&mut profile);
    assert_eq!(profile, [310, 420, 515, 420, 310]);
}

#[test]
fn add_return_leg_has_nothing_to_add_to_tiny_trails() {
    let mut none: Vec<i32> = Vec::new();
    add_return_leg(&mut none);
    assert!(none.is_empty());

    let mut one = vec![640];
    add_return_leg(&mut one);
    assert_eq!(one, [640]);
}
