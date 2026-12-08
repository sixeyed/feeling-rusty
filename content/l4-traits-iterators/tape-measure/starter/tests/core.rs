use l4_tape_measure::{total, Length};

/// A length exactly as written on the cut list, with no carrying.
fn ft_in(feet: u32, inches: u32) -> Length {
    Length { feet, inches }
}

/// The feet and inches of `length`, to check it was carried.
fn parts(length: Length) -> (u32, u32) {
    (length.feet, length.inches)
}

#[test]
fn adding_without_a_carry_adds_feet_and_inches() {
    let sum = ft_in(1, 2) + ft_in(3, 4);
    assert_eq!(parts(sum), (4, 6));
}

#[test]
fn adding_carries_twelve_inches_into_a_foot() {
    let sum = ft_in(1, 8) + ft_in(0, 6);
    assert_eq!(parts(sum), (2, 2));
}

#[test]
fn adding_carries_more_than_one_foot() {
    let sum = ft_in(0, 30) + ft_in(1, 20);
    assert_eq!(parts(sum), (5, 2));
}

#[test]
fn subtracting_borrows_a_foot_when_it_needs_to() {
    let left = ft_in(5, 2) - ft_in(1, 6);
    assert_eq!(parts(left), (3, 8));
}

#[test]
fn multiplying_carries_into_feet() {
    let four_rails = ft_in(2, 9) * 4;
    assert_eq!(parts(four_rails), (11, 0));
}

#[test]
fn add_assign_carries_into_feet() {
    let mut shelf = ft_in(3, 7);
    shelf += ft_in(0, 7);
    assert_eq!(parts(shelf), (4, 2));
}

#[test]
fn a_cut_list_totals_in_feet_and_inches() {
    let cuts = [ft_in(2, 6), ft_in(1, 9), ft_in(0, 11), ft_in(1, 14)];
    assert_eq!(parts(total(&cuts)), (7, 4));
}
