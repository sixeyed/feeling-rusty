// This file has no `use` for anything in the crate: it names every item by
// its full path, as another crate that depends on yours might. So a macro
// whose expansion names `Recipe`, `Line`, `Amount` or `recipe!` without
// `$crate::` in front can't find them from here.

fn grams(name: &'static str, n: u32) -> l10_recipe_card::Line {
    l10_recipe_card::Line {
        name,
        amount: l10_recipe_card::Amount::Grams(n),
    }
}

fn millilitres(name: &'static str, n: u32) -> l10_recipe_card::Line {
    l10_recipe_card::Line {
        name,
        amount: l10_recipe_card::Amount::Millilitres(n),
    }
}

fn whole(name: &'static str, n: u32) -> l10_recipe_card::Line {
    l10_recipe_card::Line {
        name,
        amount: l10_recipe_card::Amount::Whole(n),
    }
}

#[test]
fn builds_a_recipe_with_a_line_in_each_unit() {
    let soup: l10_recipe_card::Recipe = l10_recipe_card::recipe! {
        title: "Leek and potato soup",
        serves: 4,
        leeks => 300 g,
        potatoes => 500 g,
        stock => 1200 ml,
        onion => 1,
    };
    assert_eq!(
        soup,
        l10_recipe_card::Recipe {
            title: "Leek and potato soup".to_string(),
            serves: 4,
            lines: vec![
                grams("leeks", 300),
                grams("potatoes", 500),
                millilitres("stock", 1200),
                whole("onion", 1),
            ],
        }
    );
}

#[test]
fn the_last_comma_is_optional() {
    let without = l10_recipe_card::recipe! {
        title: "Pancakes",
        serves: 2,
        flour => 100 g,
        milk => 300 ml,
        eggs => 2
    };
    let with = l10_recipe_card::recipe! {
        title: "Pancakes",
        serves: 2,
        flour => 100 g,
        milk => 300 ml,
        eggs => 2,
    };
    assert_eq!(without, with);
    assert_eq!(
        with.lines,
        vec![
            grams("flour", 100),
            millilitres("milk", 300),
            whole("eggs", 2)
        ]
    );
}

#[test]
fn a_recipe_can_have_no_ingredients() {
    let water = l10_recipe_card::recipe! { title: "Tap water", serves: 1 };
    assert_eq!(water.title, "Tap water");
    assert_eq!(water.serves, 1);
    assert!(water.lines.is_empty());
    let toast = l10_recipe_card::recipe! { title: "Air", serves: 6, };
    assert!(toast.lines.is_empty());
}

#[test]
fn title_and_serves_can_be_expressions() {
    let guests = 3;
    let name = String::from("Scones");
    let scones = l10_recipe_card::recipe! {
        title: name.as_str(),
        serves: guests * 4,
        flour => 225 g,
    };
    assert_eq!(scones.title, "Scones");
    assert_eq!(scones.serves, 12);
}

#[test]
fn the_callers_variables_keep_their_own_values_inside_the_macro() {
    // Names a macro might well use for its own locals. Hygiene keeps the
    // macro's locals and these apart, whatever the macro calls its own.
    let lines: u32 = 6;
    let recipe = "Caller's crumble";
    let title = 2;
    let crumble = l10_recipe_card::recipe! {
        title: recipe,
        serves: lines + title,
        apples => 4,
    };
    assert_eq!(crumble.title, "Caller's crumble");
    assert_eq!(crumble.serves, 8);
    assert_eq!(crumble.lines, vec![whole("apples", 4)]);
}

#[test]
fn ingredients_works_from_here_too() {
    let list = l10_recipe_card::ingredients![sugar => 50, butter => 50];
    assert_eq!(
        list,
        vec![
            l10_recipe_card::Ingredient {
                name: "sugar",
                grams: 50
            },
            l10_recipe_card::Ingredient {
                name: "butter",
                grams: 50
            },
        ]
    );
}
