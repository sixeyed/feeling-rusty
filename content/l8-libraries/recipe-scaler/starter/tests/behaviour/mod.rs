//! What the warehouse sees: recipes read, scaled and saved. These pass on
//! the starter, and every stage's tests include them, so documenting the
//! library can't change what it does.

use l8_recipe_scaler::{Ingredient, ParseError, Recipe, Unit};
use std::fs;

fn amounts(recipe: &Recipe) -> Vec<u32> {
    recipe.ingredients().iter().map(|i| i.amount).collect()
}

#[test]
fn scaling_rounds_weights_to_the_nearest_unit_and_whole_items_up() {
    let card = "Serves 4\n250 g plain flour\n10 ml vanilla\n3 eggs\n1 g salt";
    let pancakes = Recipe::parse(card).expect("the card is valid");

    let for_six = pancakes.scale(6);
    assert_eq!(for_six.serves(), 6);
    assert_eq!(
        amounts(&for_six),
        [375, 15, 5, 2],
        "4 to 6 is half as much again"
    );

    let for_one = pancakes.scale(1);
    assert_eq!(
        amounts(&for_one),
        [63, 3, 1, 1],
        "nothing goes down to nothing"
    );
    assert_eq!(
        amounts(&pancakes),
        [250, 10, 3, 1],
        "the original doesn't change"
    );
}

#[test]
fn parse_reads_a_card_that_save_writes_back() {
    let recipe = Recipe::new(
        2,
        vec![
            Ingredient {
                name: String::from("arborio rice"),
                amount: 150,
                unit: Unit::Grams,
            },
            Ingredient {
                name: String::from("shallots"),
                amount: 2,
                unit: Unit::Whole,
            },
        ],
    );
    let dir = std::env::temp_dir().join(format!("l8-recipe-scaler-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("can make a folder in the temp directory");
    let path = dir.join("risotto.txt");

    recipe.save(&path).expect("can write the card");
    let text = fs::read_to_string(&path).expect("can read the card back");
    fs::remove_dir_all(&dir).expect("can tidy up");

    assert_eq!(text, "Serves 2\n150 g arborio rice\n2 shallots\n");
    assert_eq!(Recipe::parse(&text), Ok(recipe));
}

#[test]
fn parse_says_what_is_wrong_with_a_card() {
    assert_eq!(Recipe::parse("200 g flour"), Err(ParseError::NoServes));
    assert_eq!(Recipe::parse("Serves 0\n2 eggs"), Err(ParseError::NoServes));
    assert_eq!(
        Recipe::parse("Serves 2\n\n2 eggs\ng flour\n100 ml"),
        Err(ParseError::BadLine(4))
    );
}
