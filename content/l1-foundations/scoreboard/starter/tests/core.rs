use l1_scoreboard::{best_round, double_final, total, ROUNDS};

#[test]
fn total_adds_up_a_full_game() {
    let scores: [i32; ROUNDS] = [4, 7, 0, 12, 3];
    assert_eq!(total(&scores), 26);
}

#[test]
fn total_works_on_part_of_a_game() {
    let scores = [4, 7, 0, 12, 3];
    assert_eq!(total(&scores[..2]), 11, "first two rounds");
    assert_eq!(total(&scores[3..]), 15, "last two rounds");
    assert_eq!(total(&[]), 0, "no rounds at all");
}

#[test]
fn total_copes_with_negative_scores() {
    assert_eq!(total(&[5, -8, 2]), -1);
}

#[test]
fn best_round_gives_the_round_number_and_the_score() {
    assert_eq!(best_round(&[4, 7, 0, 12, 3]), (4, 12));
    assert_eq!(best_round(&[9, 1, 1, 1, 1]), (1, 9), "rounds count from 1");
}

#[test]
fn best_round_picks_the_earliest_when_scores_are_tied() {
    assert_eq!(best_round(&[3, 9, 4, 9, 1]), (2, 9));
}

#[test]
fn best_round_works_when_every_score_is_negative() {
    assert_eq!(best_round(&[-5, -2, -9, -4, -7]), (2, -2));
}

#[test]
fn double_final_doubles_only_the_last_round_and_leaves_the_original_alone() {
    let scores = [4, 7, 0, 12, 3];
    let doubled = double_final(scores);
    assert_eq!(doubled, [4, 7, 0, 12, 6]);
    assert_eq!(
        scores,
        [4, 7, 0, 12, 3],
        "the caller's array is a separate copy"
    );
}
