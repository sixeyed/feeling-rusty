<!-- stage: core -->
The three signatures look similar but they take their scores in three different ways, and that is the point of the stage.

`total` takes a slice, `&[i32]`. A slice is a borrowed view of some elements, with a length known only at run time, so the same function works for a whole array (`&game`), part of one (`&game[..2]`) and an empty list. This is the type to reach for whenever a function only needs to read a run of values.

`best_round` takes `&[i32; ROUNDS]`, a reference to an array of exactly five. The length is part of the type, so passing four scores is a compile error, and the function can rely on there being a first element. The common mistake here is starting with `let mut best_score = 0;`: that gives the wrong answer when every score is negative. Tracking the *position* of the best round avoids inventing a starting score at all. Using `>` rather than `>=` keeps the earliest round when scores are tied.

`double_final` takes the array by value. Arrays of integers are copied when passed, so the function gets its own copy and the caller's array is untouched, which is what the last test checks. Writing `mut` before the parameter name makes that local copy changeable.

```rust
pub fn total(scores: &[i32]) -> i32 {
    scores.iter().sum()
}

pub fn best_round(scores: &[i32; ROUNDS]) -> (usize, i32) {
    let mut best = 0;
    for round in 1..ROUNDS {
        if scores[round] > scores[best] {
            best = round;
        }
    }
    (best + 1, scores[best])
}

pub fn double_final(mut scores: [i32; ROUNDS]) -> [i32; ROUNDS] {
    scores[ROUNDS - 1] *= 2;
    scores
}
```

`scores.iter().sum()` is the short way to write the loop you probably wrote for `total`:

```rust
let mut sum = 0;
for score in scores {
    sum += score;
}
sum
```

Both are fine. The other thing to watch is the off-by-one in `best_round`: the index is 0-based and the round number is 1-based, so the conversion happens once, at the end, in `best + 1`. `scores[ROUNDS - 1]` is the last element; `scores[ROUNDS]` is one past the end, and indexing is always bounds-checked, so it can never quietly read whatever happens to be next in memory.

<!-- stage: stretch1 -->
A `Vec<i32>` is a list that owns its elements and can grow. The pattern for building one is always the same: make it with `let mut`, push onto it, and return it as the last expression.

`running_totals` carries a sum along and pushes a snapshot of it after each score. `Vec::with_capacity(n)` is `Vec::new()` with a hint about the final size, so the vector doesn't have to resize as it grows; it's an optimisation, not a requirement.

`ranked` can't sort its input. A `&[i32]` is a read-only borrow, and the compiler rejects `scores.sort()` with "cannot borrow as mutable". So you copy the slice into a vector you own with `to_vec()` and sort that. Note that `sort` and `reverse` work in place and return nothing, so `scores.to_vec().sort()` as the last line doesn't give you a sorted vector; it gives you `()` and a type error. They have to be separate statements on a named variable.

`top_n` reuses `ranked` and then shortens the result. `truncate(n)` is safe when `n` is larger than the length; it simply does nothing.

```rust
pub fn running_totals(scores: &[i32]) -> Vec<i32> {
    let mut totals = Vec::with_capacity(scores.len());
    let mut sum = 0;
    for score in scores {
        sum += score;
        totals.push(sum);
    }
    totals
}

pub fn ranked(scores: &[i32]) -> Vec<i32> {
    let mut sorted = scores.to_vec();
    sorted.sort_unstable();
    sorted.reverse();
    sorted
}

pub fn top_n(scores: &[i32], n: usize) -> Vec<i32> {
    let mut top = ranked(scores);
    top.truncate(n);
    top
}
```

`sort_unstable` is a slightly faster sort that doesn't promise to keep equal elements in their original order. For plain integers you can't tell equal elements apart, so nothing is lost; `sort()` is just as correct.

The trap in `top_n` is slicing: `ranked(scores)[..n].to_vec()` reads nicely and panics as soon as `n` is bigger than the number of scores, with "range end index 5 out of range for slice of length 2". If you do want to slice, clamp first: `&sorted[..n.min(sorted.len())]`. That panic is the subject of the next stage.

<!-- stage: stretch2 -->
Indexing with `[]` is a promise that the position exists, and Rust checks the promise at run time: break it and the program panics. That is the right tool when a bad index would be a bug in your own code, as in the core stage where the array length was fixed. When the index comes from outside, as a round number does here, a missing element is a normal case and `get` is the right tool. It returns an `Option`, and `match` makes you say what happens in both cases; you can't forget the `None`.

`describe_round` has a second trap. `round` is a `usize`, which can't be negative, so `round - 1` for round 0 doesn't give -1: in a debug build it panics with "attempt to subtract with overflow". Round 0 has to be handled before the subtraction.

`round_wins` has to walk the longer of the two lists, so the loop runs to `a.len().max(b.len())` and uses `get` on both. Matching on a tuple of the two results lays out every combination. The guards (`if x > y`) split the "both played" case, and the final `_` arm covers draws.

```rust
pub fn describe_round(scores: &[i32], round: usize) -> String {
    if round == 0 {
        return format!("Round {round} not played");
    }
    match scores.get(round - 1) {
        Some(score) => format!("Round {round} score: {score}"),
        None => format!("Round {round} not played"),
    }
}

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
```

When you only care about the `Some` case, `if let Some(score) = scores.get(i) { ... }` is a shorter form of the same `match`.

An alternative for `round_wins` is to check `i < a.len()` yourself and then index. It works, but the check and the index are two separate things you have to keep in agreement, and `get` does both at once. Another tempting shortcut is to treat a missing round as a score of 0, which goes wrong as soon as the other player scores a negative number in that round: they played, and they should still win it.

<!-- stage: stretch3 -->
You already know how to sort numbers. The trick in this stage is that tuples can be sorted too, and they compare field by field: first fields first, and second fields only when the first are equal. So if you can arrange for "the right order" to be plain ascending order of some tuple, `sort` does the rest.

The table wants scores descending and names ascending. Put the score first and the name second, and flip only the score. The simple way to flip it is to negate: `(-score, name)` sorts the biggest score first, and ties fall through to the name in normal alphabetical order. The solution uses `std::cmp::Reverse` instead, a tiny wrapper from the standard library whose only job is to reverse comparisons. It says what it means and it also copes with `i32::MIN`, the one value that can't be negated.

`for &(name, score) in players` destructures each tuple as the loop goes. The `&` in the pattern is there because looping over a slice hands you references to its elements; the pattern takes the reference off so `name` is a `&str` and `score` is an `i32`.

```rust
use std::cmp::Reverse;

pub fn standings(players: &[(&str, i32)]) -> Vec<(String, i32)> {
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

pub fn winner_margin(players: &[(&str, i32)]) -> (String, i32) {
    let table = standings(players);
    let (winner, best) = &table[0];
    let margin = match table.get(1) {
        Some((_, second)) => best - second,
        None => 0,
    };
    (winner.clone(), margin)
}
```

`winner_margin` uses both kinds of access from the last stage on purpose. `table[0]` is a promise: the brief says there is at least one player, so a panic there would mean the caller broke the rules. `table.get(1)` is a question: second place may or may not exist. The pattern `Some((_, second))` reaches inside the `Option` and the tuple in one go, ignoring the name.

The mistake to avoid is sorting ascending and then calling `.reverse()`: that gets the scores right and puts tied players in reverse alphabetical order.

Once you've met closures you'll usually write this with `sort_by`, which takes the comparison as a small function: `table.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)))`. It skips the intermediate vector, at the cost of a denser line.
