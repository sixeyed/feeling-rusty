use l4_tape_measure::{tally, total, Length};
use std::cmp::Ordering;

/// A length exactly as written on the cut list, with no carrying.
fn ft_in(feet: u32, inches: u32) -> Length {
    Length { feet, inches }
}

#[test]
fn a_foot_is_twelve_inches() {
    let per_foot: u32 = Length::INCHES_PER_FOOT;
    assert_eq!(per_foot, 12);
    assert_eq!(Length::from_inches(per_foot * 3 + 5).feet, 3);
}

#[test]
fn zero_is_no_length_at_all() {
    let zero: Length = Length::ZERO;
    assert_eq!(zero.total_inches(), 0);
    assert_eq!(total(&[]), Length::ZERO);
    let shelf = ft_in(3, 4);
    assert_eq!(shelf + Length::ZERO, shelf);
    assert_eq!(shelf - shelf, Length::ZERO);
}

#[test]
fn comparisons_go_by_the_whole_length() {
    let one_foot_fourteen = ft_in(1, 14);
    let two_feet = ft_in(2, 0);
    assert!(one_foot_fourteen > two_feet);
    assert!(two_feet < one_foot_fourteen);
    assert!(ft_in(1, 12) <= two_feet);
    assert!(ft_in(1, 12) >= two_feet);
}

#[test]
fn cmp_agrees_with_equality() {
    let two_feet = ft_in(2, 0);
    assert_eq!(ft_in(1, 12).cmp(&two_feet), Ordering::Equal);
    assert_eq!(ft_in(1, 14).cmp(&two_feet), Ordering::Greater);
    assert_eq!(ft_in(0, 23).cmp(&two_feet), Ordering::Less);
}

#[test]
fn a_cut_list_sorts_shortest_first() {
    let mut cuts = vec![
        ft_in(1, 14),
        ft_in(2, 0),
        ft_in(0, 30),
        ft_in(1, 11),
        ft_in(2, 1),
    ];
    cuts.sort();
    let mut inches = Vec::new();
    for cut in &cuts {
        inches.push(cut.total_inches());
    }
    assert_eq!(inches, [23, 24, 25, 26, 30]);
}

#[test]
fn a_tally_counts_each_length_once_shortest_first() {
    let cuts = [
        ft_in(1, 14),
        ft_in(2, 0),
        ft_in(1, 12),
        ft_in(0, 26),
        ft_in(1, 6),
        ft_in(0, 24),
    ];
    let mut rows = Vec::new();
    for (length, count) in &tally(&cuts) {
        rows.push((length.total_inches(), *count));
    }
    assert_eq!(rows, [(18, 1), (24, 3), (26, 2)]);
}
