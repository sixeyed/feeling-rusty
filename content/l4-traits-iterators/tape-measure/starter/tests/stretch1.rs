use l4_tape_measure::{how_many, Length};

/// A length exactly as written on the cut list, with no carrying.
fn ft_in(feet: u32, inches: u32) -> Length {
    Length { feet, inches }
}

#[test]
fn one_foot_twelve_equals_two_feet() {
    assert_eq!(ft_in(1, 12), ft_in(2, 0));
}

#[test]
fn a_length_written_in_inches_equals_the_same_in_feet() {
    assert_eq!(ft_in(0, 30), ft_in(2, 6));
    assert_eq!(ft_in(0, 30), ft_in(1, 18));
}

#[test]
fn different_lengths_are_not_equal() {
    assert_ne!(ft_in(2, 0), ft_in(2, 1));
    assert_ne!(ft_in(1, 12), ft_in(1, 0));
    assert_ne!(ft_in(0, 12), ft_in(12, 0));
}

#[test]
fn a_sum_equals_the_length_it_adds_up_to() {
    let sum = ft_in(1, 8) + ft_in(0, 6);
    assert_eq!(sum, ft_in(1, 14));
}

#[test]
fn how_many_counts_a_length_however_it_was_written() {
    let cuts = [ft_in(2, 0), ft_in(1, 12), ft_in(3, 0), ft_in(0, 24)];
    assert_eq!(how_many(&cuts, ft_in(2, 0)), 3);
    assert_eq!(how_many(&cuts, ft_in(2, 12)), 1);
    assert_eq!(how_many(&cuts, ft_in(4, 0)), 0);
}
