# Recipe scaler

Scale recipe cards to the number of people you're cooking for.

Read a card with `Recipe::parse`, scale it with `Recipe::scale`, and write it
back with `Recipe::save`. Weights and volumes round to the nearest gram or
millilitre; whole items, such as eggs, round up.

## Install

```sh
cargo add l8-recipe-scaler
```

## Quick start

```rust
use l8_recipe_scaler::Recipe;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let card = "Serves 2\n150 g rice\n400 ml stock\n2 shallots";
    let risotto = Recipe::parse(card)?;

    let for_five = risotto.scale(5);
    assert_eq!(for_five.to_string(), "Serves 5\n375 g rice\n1000 ml stock\n5 shallots\n");
    Ok(())
}
```
