<!-- stage: core -->
Each function is a walk along the scores. For `best_round`, think about what you need to remember as you go, and what a safe starting value for "best so far" is when every score might be negative. For `double_final`, notice that you were given the array itself, not a reference to it.

---

`for score in scores` visits each value in a slice, and `for round in 0..ROUNDS` gives you positions to use as `scores[round]`. A tuple is built with brackets: `(round_number, score)`. Arrays of integers are copied when passed by value, so a parameter declared `mut scores: [i32; ROUNDS]` is your own copy to change.

---

`total`: a `let mut sum = 0;`, a `for` loop that adds each score, and `sum` as the last line. `best_round`: don't start from a made-up score such as 0; keep `let mut best = 0;` as the *position* of the best round so far, loop over positions `1..ROUNDS`, and move `best` only when `scores[round] > scores[best]` (strictly greater keeps the earliest on ties). Return `(best + 1, scores[best])`. `double_final`: put `mut` in front of the parameter name, double `scores[ROUNDS - 1]`, and return `scores`.

<!-- stage: stretch1 -->
All three functions start with an empty or copied list and end by returning it. For `top_n`, you've already written most of it: which of the other two functions does the hard part?

---

`Vec::new()` makes an empty vector and `.push(value)` adds to the end; the variable has to be `let mut`. `scores.to_vec()` copies a slice into a new `Vec` that you own. `.sort()` sorts a vector in place from lowest to highest, and `.reverse()` flips it. `.truncate(n)` cuts a vector down to at most `n` items and does nothing if it is already shorter.

---

`running_totals`: keep a `sum` outside the loop; inside, add the score to `sum` and then `push(sum)`. `ranked`: `let mut sorted = scores.to_vec();` then `sorted.sort();` and `sorted.reverse();` as separate statements (they change the vector and return nothing, so they can't be the function's last expression), then `sorted`. `top_n`: call `ranked(scores)` into a `let mut`, `truncate(n)`, return it. If you slice instead, `&v[..n]` panics when `n` is bigger than `v.len()`.

<!-- stage: stretch2 -->
In both functions the danger is asking for a position that isn't there. For `describe_round`, there are two different ways a round number can be bad: too big, and one other. For `round_wins`, how many rounds do you need to look at when one player played more than the other?

---

`scores.get(i)` never panics; `match` on it with `Some(score)` and `None` arms as shown in the brief. Round numbers and indexes are `usize`, which can't go below zero, so `round - 1` panics when `round` is 0: deal with 0 before you subtract. You can match on two things at once by putting them in a tuple: `match (a.get(i), b.get(i)) { (Some(x), Some(y)) => ..., (Some(_), None) => ..., ... }`.

---

`describe_round`: first `if round == 0 { return format!("Round {round} not played"); }`, then `match scores.get(round - 1)` with one `format!` per arm. `round_wins`: two counters, and a `for i in 0..a.len().max(b.len())` loop so you cover the longer list. Inside, match on the tuple `(a.get(i), b.get(i))`: both `Some` means compare the two scores with `if`/`else if` (a draw adds nothing); `(Some(_), None)` is a win for `a`; `(None, Some(_))` is a win for `b`; and a final `_ => {}` arm does nothing.

<!-- stage: stretch3 -->
Sorting numbers was easy in stretch 1. The new problem is that each score has a name stuck to it, and there are two orderings at once: score going down, name going up. Try sorting a `Vec` of tuples and see what order you get.

---

`.sort()` on a `Vec` of tuples orders by the first field and uses the second to split ties. So the score has to come first in the tuples you sort, and the name second. Ascending sort puts low scores first, though, and reversing the whole list would also reverse the names. Sorting on the *negated* score fixes that: `(-score, name)`. The standard library also has `std::cmp::Reverse`, a wrapper that flips the ordering of whatever is inside it: `(Reverse(score), name)`.

---

`standings`: build a `Vec` by looping `for &(name, score) in players` and pushing `(-score, name)`; call `.sort()`; then loop over the sorted vector with `for (negated, name) in sorted` and push `(name.to_string(), -negated)` onto the result. `winner_margin`: call `standings(players)`, take the first entry with `let (winner, best) = &table[0];`, then `match table.get(1)` to find second place: `Some((_, second)) => best - second`, `None => 0`. Return `(winner.clone(), margin)`.
