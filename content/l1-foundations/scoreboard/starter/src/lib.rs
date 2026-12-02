//! A scoreboard for game night.
//!
//! A full game is always `ROUNDS` rounds, and a player's scores for a game
//! are kept in an array with one entry per round. Scores can be negative.

/// The number of rounds in a full game.
pub const ROUNDS: usize = 5;

/// Adds up a list of scores.
pub fn total(scores: &[i32]) -> i32 {
    todo!()
}

/// Finds a player's best round in a full game: the round number (the first
/// round is 1) and the score in that round.
pub fn best_round(scores: &[i32; ROUNDS]) -> (usize, i32) {
    todo!()
}

/// Returns the scores with the final round counted double.
pub fn double_final(scores: [i32; ROUNDS]) -> [i32; ROUNDS] {
    todo!()
}
