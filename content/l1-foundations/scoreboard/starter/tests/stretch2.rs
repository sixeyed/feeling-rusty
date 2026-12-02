use l1_scoreboard::{describe_round, round_wins};

#[test]
fn describes_a_round_that_was_played() {
    let scores = [4, 7, -2];
    assert_eq!(describe_round(&scores, 1), "Round 1 score: 4");
    assert_eq!(describe_round(&scores, 3), "Round 3 score: -2");
}

#[test]
fn a_round_past_the_end_is_not_played() {
    let scores = [4, 7, -2];
    assert_eq!(describe_round(&scores, 4), "Round 4 not played");
    assert_eq!(describe_round(&[], 1), "Round 1 not played");
}

#[test]
fn round_zero_is_not_played_and_does_not_panic() {
    assert_eq!(describe_round(&[4, 7, -2], 0), "Round 0 not played");
}

#[test]
fn round_wins_counts_who_scored_more_in_each_round() {
    assert_eq!(round_wins(&[5, 2, 9], &[3, 4, 1]), (2, 1));
}

#[test]
fn drawn_rounds_count_for_nobody() {
    assert_eq!(round_wins(&[5, 2, 9], &[5, 2, 10]), (0, 1));
}

#[test]
fn a_player_wins_the_rounds_their_opponent_missed() {
    assert_eq!(round_wins(&[5, 2, 9, 1], &[6, 1]), (3, 1));
    assert_eq!(round_wins(&[], &[-4, 0]), (0, 2));
}

#[test]
fn nobody_wins_when_nobody_played() {
    assert_eq!(round_wins(&[], &[]), (0, 0));
}
