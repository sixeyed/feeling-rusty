use l10_recipe_card::{ingredients, Ingredient};

fn weighed(name: &'static str, grams: u32) -> Ingredient {
    Ingredient { name, grams }
}

#[test]
fn builds_the_list_in_the_order_written() {
    let list: Vec<Ingredient> = ingredients![oats => 250, butter => 125, golden_syrup => 100];
    assert_eq!(
        list,
        vec![
            weighed("oats", 250),
            weighed("butter", 125),
            weighed("golden_syrup", 100)
        ]
    );
}

#[test]
fn a_comma_after_the_last_ingredient_is_allowed() {
    let list = ingredients![
        flour => 200,
        sugar => 50,
    ];
    assert_eq!(list, vec![weighed("flour", 200), weighed("sugar", 50)]);
}

#[test]
fn one_ingredient_and_no_ingredients_both_work() {
    assert_eq!(ingredients![salt => 5], vec![weighed("salt", 5)]);
    let nothing: Vec<Ingredient> = ingredients![];
    assert!(nothing.is_empty());
}

#[test]
fn a_weight_can_be_any_expression() {
    let base = 100;
    let list = ingredients![butter => 2 * 60, sugar => base + 25, eggs => base / 2];
    assert_eq!(
        list,
        vec![
            weighed("butter", 120),
            weighed("sugar", 125),
            weighed("eggs", 50)
        ]
    );
}

#[test]
fn a_long_list_keeps_every_ingredient() {
    let list = ingredients![
        flour => 450, yeast => 7, salt => 10, sugar => 25, butter => 30,
        milk => 150, water => 150, raisins => 100, peel => 50,
    ];
    let names: Vec<&str> = list.iter().map(|item| item.name).collect();
    assert_eq!(
        names,
        ["flour", "yeast", "salt", "sugar", "butter", "milk", "water", "raisins", "peel"]
    );
    assert_eq!(list.iter().map(|item| item.grams).sum::<u32>(), 972);
}
