use l3_kitchen_scales::{
    dough_weight, heaviest, hydration, scale_grams, scale_millilitres, Grams, Millilitres,
};

#[test]
fn amounts_compare_equal_by_value() {
    assert_eq!(Grams(250), Grams(250));
    assert_ne!(Grams(250), Grams(251));
    assert_eq!(Millilitres(100), Millilitres(100));
}

#[test]
fn scaled_amounts_can_be_checked_without_unwrapping_them() {
    assert_eq!(scale_grams(Grams(250), 4, 6), Grams(375));
    assert_eq!(scale_millilitres(Millilitres(350), 4, 3), Millilitres(262));
}

#[test]
fn debug_output_names_the_unit() {
    assert_eq!(format!("{:?}", Grams(250)), "Grams(250)");
    assert_eq!(format!("{:?}", Millilitres(80)), "Millilitres(80)");
}

#[test]
fn amounts_of_the_same_unit_can_be_ordered() {
    assert!(Grams(90) < Grams(100));
    assert!(Grams(100) >= Grams(100));
    assert!(Millilitres(300) > Millilitres(25));
}

#[test]
fn an_amount_can_be_used_again_after_passing_it_on() {
    let flour = Grams(500);
    let water = Millilitres(350);
    assert_eq!(hydration(flour, water), 70);
    // Passed to hydration, and still ours to pass again.
    assert_eq!(dough_weight(flour, water, Grams(10)), Grams(860));
    assert_eq!(flour, Grams(500));
}

#[test]
fn heaviest_finds_the_largest_weight() {
    let weights = [Grams(200), Grams(450), Grams(90)];
    assert_eq!(heaviest(&weights), Some(Grams(450)));
    assert_eq!(heaviest(&weights[2..]), Some(Grams(90)));
    // The weights are still there afterwards.
    assert_eq!(weights[1], Grams(450));
}

#[test]
fn heaviest_of_nothing_is_none() {
    assert_eq!(heaviest(&[]), None);
}
