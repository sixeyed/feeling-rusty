//! A scoreboard for game night.
//!
//! A full game is always `ROUNDS` rounds, and a player's scores for a game
//! are kept in an array with one entry per round. Scores can be negative.

use std::cmp::Reverse;

/// The number of rounds in a full game.
pub const ROUNDS: usize = 5;

/// Adds up a list of scores.
pub fn total(scores: &[i32]) -> i32 {
    scores.iter().sum()
}

/// Finds a player's best round in a full game: the round number (the first
/// round is 1) and the score in that round.
///
/// If several rounds share the best score, the earliest one wins.
pub fn best_round(scores: &[i32; ROUNDS]) -> (usize, i32) {
    let mut best = 0;
    for round in 1..ROUNDS {
        if scores[round] > scores[best] {
            best = round;
        }
    }
    (best + 1, scores[best])
}

/// Returns the scores with the final round counted double.
pub fn double_final(mut scores: [i32; ROUNDS]) -> [i32; ROUNDS] {
    scores[ROUNDS - 1] *= 2;
    scores
}

/// The player's total after each round: entry 0 is the first score, entry 1
/// is the first two added together, and so on.
pub fn running_totals(scores: &[i32]) -> Vec<i32> {
    let mut totals = Vec::with_capacity(scores.len());
    let mut sum = 0;
    for score in scores {
        sum += score;
        totals.push(sum);
    }
    totals
}

/// The scores sorted from highest to lowest.
pub fn ranked(scores: &[i32]) -> Vec<i32> {
    let mut sorted = scores.to_vec();
    sorted.sort_unstable();
    sorted.reverse();
    sorted
}

/// The `n` highest scores, highest first. If there are fewer than `n` scores
/// they are all returned.
pub fn top_n(scores: &[i32], n: usize) -> Vec<i32> {
    let mut top = ranked(scores);
    top.truncate(n);
    top
}

/// Describes one round, counting from 1: `"Round 2 score: 7"`, or
/// `"Round 9 not played"` if there is no score for that round.
pub fn describe_round(scores: &[i32], round: usize) -> String {
    if round == 0 {
        return format!("Round {round} not played");
    }
    match scores.get(round - 1) {
        Some(score) => format!("Round {round} score: {score}"),
        None => format!("Round {round} not played"),
    }
}

/// Compares two players round by round and returns how many rounds each won,
/// as `(wins for a, wins for b)`.
///
/// A drawn round counts for nobody. If only one player has a score for a
/// round, that player wins it.
pub fn round_wins(a: &[i32], b: &[i32]) -> (u32, u32) {
    let mut a_wins = 0;
    let mut b_wins = 0;
    for round in 0..a.len().max(b.len()) {
        match (a.get(round), b.get(round)) {
            (Some(x), Some(y)) if x > y => a_wins += 1,
            (Some(x), Some(y)) if y > x => b_wins += 1,
            (Some(_), None) => a_wins += 1,
            (None, Some(_)) => b_wins += 1,
            _ => {}
        }
    }
    (a_wins, b_wins)
}

/// The league table: every player with their score, highest score first.
/// Players on the same score are listed in alphabetical order.
pub fn standings(players: &[(&str, i32)]) -> Vec<(String, i32)> {
    // Tuples sort by their first field, then their second, so sorting on
    // (score reversed, name) gives exactly the order the table needs.
    let mut keyed = Vec::with_capacity(players.len());
    for &(name, score) in players {
        keyed.push((Reverse(score), name));
    }
    keyed.sort_unstable();

    let mut table = Vec::with_capacity(keyed.len());
    for (Reverse(score), name) in keyed {
        table.push((name.to_string(), score));
    }
    table
}

/// The winner's name and how many points clear of second place they are.
/// With only one player the margin is 0.
///
/// # Panics
///
/// Panics if `players` is empty.
pub fn winner_margin(players: &[(&str, i32)]) -> (String, i32) {
    let table = standings(players);
    let (winner, best) = &table[0];
    let margin = match table.get(1) {
        Some((_, second)) => best - second,
        None => 0,
    };
    (winner.clone(), margin)
}
