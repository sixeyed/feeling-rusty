use l3_kitchen_scales::{Grams, Millilitres, Settings};

#[test]
fn grams_and_millilitres_default_to_zero() {
    assert_eq!(Grams::default(), Grams(0));
    assert_eq!(Millilitres::default(), Millilitres(0));
}

#[test]
fn default_settings_are_recipes_for_four_and_no_bowl() {
    assert_eq!(
        Settings::default(),
        Settings {
            servings: 4,
            tare: Grams(0),
        }
    );
}

#[test]
fn settings_can_change_one_field_and_default_the_rest() {
    let settings = Settings {
        tare: Grams(320),
        ..Settings::default()
    };
    assert_eq!(settings.servings, 4);
    assert_eq!(settings.tare, Grams(320));
}

#[test]
fn net_weight_takes_off_the_bowl() {
    let settings = Settings {
        tare: Grams(320),
        ..Settings::default()
    };
    assert_eq!(settings.net_weight(Grams(820)), Grams(500));
    assert_eq!(settings.net_weight(Grams(320)), Grams(0));
    // No bowl: the reading is the weight.
    assert_eq!(Settings::default().net_weight(Grams(75)), Grams(75));
}

#[test]
fn net_weight_never_goes_below_nothing() {
    let settings = Settings {
        tare: Grams(320),
        ..Settings::default()
    };
    assert_eq!(settings.net_weight(Grams(100)), Grams(0));
}

#[test]
fn for_people_scales_from_the_books_servings() {
    let settings = Settings::default();
    assert_eq!(settings.for_people(Grams(400), 6), Grams(600));
    let for_two = Settings {
        servings: 2,
        ..Settings::default()
    };
    assert_eq!(for_two.for_people(Grams(400), 6), Grams(1200));
}
