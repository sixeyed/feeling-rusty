//! What the garden centre sees: plans read, scaled and saved. These pass
//! on the starter, and every stage's tests include them, so documenting the
//! library can't change what it does.

use l8_planting_plan::{Material, ParseError, Plan, Unit};
use std::fs;

fn amounts(plan: &Plan) -> Vec<u32> {
    plan.materials().iter().map(|m| m.amount).collect()
}

#[test]
fn scaling_rounds_weights_to_the_nearest_unit_and_whole_items_up() {
    let text = "Area 4\n250 g grass seed\n10 l topsoil\n3 shrubs\n1 g clover seed";
    let lawn = Plan::parse(text).expect("the plan is valid");

    let bigger = lawn.scale(6);
    assert!(bigger.to_string().starts_with("Area 6\n"));
    assert_eq!(
        amounts(&bigger),
        [375, 15, 5, 2],
        "4 to 6 square metres is half as much again"
    );

    let smaller = lawn.scale(1);
    assert_eq!(
        amounts(&smaller),
        [63, 3, 1, 1],
        "nothing goes down to nothing"
    );
    assert_eq!(
        amounts(&lawn),
        [250, 10, 3, 1],
        "the original doesn't change"
    );
}

#[test]
fn parse_reads_a_plan_that_save_writes_back() {
    let plan = Plan::new(
        2,
        vec![
            Material {
                name: String::from("wildflower seed"),
                amount: 150,
                unit: Unit::Grams,
            },
            Material {
                name: String::from("hazel stakes"),
                amount: 2,
                unit: Unit::Whole,
            },
        ],
    );
    let dir = std::env::temp_dir().join(format!("l8-planting-plan-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("can make a folder in the temp directory");
    let path = dir.join("meadow.txt");

    plan.save(&path).expect("can write the plan");
    let text = fs::read_to_string(&path).expect("can read the plan back");
    fs::remove_dir_all(&dir).expect("can tidy up");

    assert_eq!(text, "Area 2\n150 g wildflower seed\n2 hazel stakes\n");
    assert_eq!(Plan::parse(&text), Ok(plan));
}

#[test]
fn parse_says_what_is_wrong_with_a_plan() {
    assert_eq!(Plan::parse("200 g grass seed"), Err(ParseError::NoArea));
    assert_eq!(Plan::parse("Area 0\n2 shrubs"), Err(ParseError::NoArea));
    assert_eq!(
        Plan::parse("Area 2\n\n2 shrubs\ng grass seed\n100 l"),
        Err(ParseError::BadLine(4))
    );
}
