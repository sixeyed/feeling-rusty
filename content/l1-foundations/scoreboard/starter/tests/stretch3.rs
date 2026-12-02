use l1_scoreboard::{standings, winner_margin};

fn entry(name: &str, score: i32) -> (String, i32) {
    (name.to_string(), score)
}

#[test]
fn standings_lists_the_highest_score_first() {
    let players = [("Priya", 31), ("Tomasz", 48), ("Ines", 12)];
    assert_eq!(
        standings(&players),
        vec![entry("Tomasz", 48), entry("Priya", 31), entry("Ines", 12)]
    );
}

#[test]
fn players_on_the_same_score_are_listed_alphabetically() {
    let players = [("Wren", 20), ("Priya", 35), ("Bao", 20), ("Ines", 20)];
    assert_eq!(
        standings(&players),
        vec![
            entry("Priya", 35),
            entry("Bao", 20),
            entry("Ines", 20),
            entry("Wren", 20)
        ]
    );
}

#[test]
fn standings_handles_negative_scores() {
    let players = [("Ines", -4), ("Bao", 0), ("Wren", -10)];
    assert_eq!(
        standings(&players),
        vec![entry("Bao", 0), entry("Ines", -4), entry("Wren", -10)]
    );
}

#[test]
fn standings_of_an_empty_board_is_empty() {
    assert_eq!(standings(&[]), vec![]);
}

#[test]
fn winner_margin_names_the_winner_and_the_gap_to_second_place() {
    let players = [("Priya", 31), ("Tomasz", 48), ("Ines", 12)];
    assert_eq!(winner_margin(&players), entry("Tomasz", 17));
}

#[test]
fn a_tie_for_first_has_a_margin_of_zero() {
    let players = [("Wren", 40), ("Bao", 40), ("Ines", 12)];
    assert_eq!(winner_margin(&players), entry("Bao", 0));
}

#[test]
fn a_lone_player_wins_with_a_margin_of_zero() {
    assert_eq!(winner_margin(&[("Ines", 12)]), entry("Ines", 0));
}
