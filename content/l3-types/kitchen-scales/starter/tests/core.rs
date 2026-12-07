use l3_kitchen_scales::{
    dough_summary, dough_weight, hydration, scale_grams, scale_millilitres, water_weight, Grams,
    Millilitres,
};

#[test]
fn scale_grams_takes_and_gives_grams() {
    let flour: Grams = scale_grams(Grams(250), 4, 6);
    assert_eq!(flour.0, 375);
    assert_eq!(scale_grams(Grams(500), 4, 2).0, 250);
}

#[test]
fn scale_millilitres_takes_and_gives_millilitres_rounded_down() {
    let milk: Millilitres = scale_millilitres(Millilitres(350), 4, 3);
    assert_eq!(milk.0, 262);
}

#[test]
fn water_weighs_a_gram_per_millilitre() {
    let weight: Grams = water_weight(Millilitres(350));
    assert_eq!(weight.0, 350);
}

#[test]
fn hydration_is_the_water_as_a_percentage_of_the_flour() {
    assert_eq!(hydration(Grams(500), Millilitres(350)), 70);
    assert_eq!(hydration(Grams(400), Millilitres(300)), 75);
}

#[test]
fn dough_weight_adds_everything_up_in_grams() {
    let total: Grams = dough_weight(Grams(500), Millilitres(350), Grams(10));
    assert_eq!(total.0, 860);
}

#[test]
fn dough_summary_shows_the_right_hydration() {
    assert_eq!(
        dough_summary(Grams(500), Millilitres(350), Grams(10)),
        "500 g flour, 350 ml water, 10 g salt: 860 g of dough at 70% hydration"
    );
}
