# Planting plan

Fit a planting plan to the bed you're planting.

Read a plan with `Plan::parse`, scale it to a bed of any size with
`Plan::scale`, and write it back with `Plan::save`. Seed and compost round to
the nearest gram or litre; whole items, such as plants, round up.

## Install

```sh
cargo add l8-planting-plan
```

## Quick start

```rust
use l8_planting_plan::Plan;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = "Area 2\n150 g wildflower seed\n40 l compost\n2 hazel stakes";
    let meadow = Plan::parse(text)?;

    let bigger = meadow.scale(5);
    assert_eq!(bigger.to_string(), "Area 5\n375 g wildflower seed\n100 l compost\n5 hazel stakes\n");
    Ok(())
}
```
