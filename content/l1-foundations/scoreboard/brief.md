It's game night, and you've been handed the scoreboard. A full game is always five rounds, players can lose points as well as win them, and by the end of the evening somebody will ask about a round that was never played. You'll keep score with arrays, slices, vectors and tuples.

<!-- stage: core -->
A player's scores for a full game live in an array with one entry per round. `src/lib.rs` already defines `pub const ROUNDS: usize = 5;`. Implement the three stubbed functions.

```rust
pub fn total(scores: &[i32]) -> i32
```

Adds up the scores. It takes a slice, `&[i32]`, which is a view of any number of `i32`s in a row: a whole array, part of one, or none at all.

```rust
pub fn best_round(scores: &[i32; ROUNDS]) -> (usize, i32)
```

Takes a full game (exactly `ROUNDS` scores) and returns a tuple: the number of the best round and the score in it. Rounds are numbered from 1, the way people count them. If the best score appears more than once, report the earliest round. Scores can all be negative.

```rust
pub fn double_final(scores: [i32; ROUNDS]) -> [i32; ROUNDS]
```

House rule: the final round counts double. Takes the array itself (not a reference) and returns a new array with the last score doubled.

```rust
let game = [4, 7, 0, 12, 3];
total(&game)          // 26
total(&game[..2])     // 11, just the first two rounds
best_round(&game)     // (4, 12)
double_final(game)    // [4, 7, 0, 12, 6]; `game` itself is unchanged
```

Indexes start at 0, so round 1 is `scores[0]`.

<!-- stage: stretch1 -->
Arrays have their length fixed in the type. For lists whose length you only know at run time, Rust has `Vec<T>`, a growable list. Add three functions that build and return vectors.

```rust
pub fn running_totals(scores: &[i32]) -> Vec<i32>
```

The player's total after each round: one entry per score, each being the sum of all the scores up to and including that round.

```rust
pub fn ranked(scores: &[i32]) -> Vec<i32>
```

The scores sorted from highest to lowest. Duplicates stay in.

```rust
pub fn top_n(scores: &[i32], n: usize) -> Vec<i32>
```

The `n` highest scores, highest first. If there are fewer than `n` scores, return all of them.

```rust
running_totals(&[4, 7, 0, 12, 3])   // [4, 11, 11, 23, 26]
ranked(&[4, 12, -3, 7, 12])         // [12, 12, 7, 4, -3]
top_n(&[4, 12, -3, 7, 9], 3)        // [12, 9, 7]
top_n(&[4, 12], 5)                  // [12, 4]
```

You can't sort the slice you're given, because you've only borrowed it to look at. Make your own `Vec` copy and sort that.

<!-- stage: stretch2 -->
Not every game goes the distance. Now the list of scores can be any length, and you'll be asked about rounds that don't exist.

`scores[i]` panics (the program stops with an error) if `i` is past the end. The safe way to ask is `scores.get(i)`, which gives back an `Option`: either `Some(value)` if there is something at that position, or `None` if there isn't. You'll meet `Option` properly later; for now, all you need is to `match` on it:

```rust
match scores.get(i) {
    Some(score) => { /* there is a score, use it */ }
    None => { /* nothing at that position */ }
}
```

Add two functions.

```rust
pub fn describe_round(scores: &[i32], round: usize) -> String
```

`round` counts from 1. Return `"Round 2 score: 7"` if that round was played, or `"Round 9 not played"` if it wasn't. Round 0 is never played, and asking about it must not panic.

```rust
pub fn round_wins(a: &[i32], b: &[i32]) -> (u32, u32)
```

Compares two players round by round and returns `(rounds won by a, rounds won by b)`. The higher score wins the round; a draw counts for nobody. The players may have played different numbers of rounds: if only one of them has a score for a round, that player wins it.

```rust
describe_round(&[4, 7, -2], 2)             // "Round 2 score: 7"
describe_round(&[4, 7, -2], 4)             // "Round 4 not played"
round_wins(&[5, 2, 9], &[3, 4, 1])         // (2, 1)
round_wins(&[5, 2, 9, 1], &[6, 1])         // (3, 1)
```

<!-- stage: stretch3 -->
Scores need names next to them. A player is a tuple of name and total, `(&str, i32)`, and the board is a slice of those. Add two functions.

```rust
pub fn standings(players: &[(&str, i32)]) -> Vec<(String, i32)>
```

The league table: every player, highest score first. Players on the same score are listed alphabetically by name. The names come back as `String`s (`name.to_string()` turns a `&str` into one).

```rust
pub fn winner_margin(players: &[(&str, i32)]) -> (String, i32)
```

The name of the player at the top of the standings and how many points they are ahead of second place. If there is only one player the margin is 0. You can assume there is at least one player.

```rust
let players = [("Wren", 20), ("Priya", 35), ("Bao", 20)];
standings(&players)       // [("Priya", 35), ("Bao", 20), ("Wren", 20)]
winner_margin(&players)   // ("Priya", 15)
```

Two things will help. You can pull a tuple apart as you loop: `for &(name, score) in players`. And tuples can be compared and sorted: the first fields are compared, and the second fields only matter when the first are equal. Think about what order of fields, and what tweak to the score, would make a plain `.sort()` produce the table you want.
