<!-- stage: core -->
Each function is a decision, not a calculation with steps. Before writing any code, say each rule out loud as "when ... the answer is ...". For `travel_seconds`, start by working out how many floors the trip covers, ignoring direction.

---

`if`/`else if`/`else` without semicolons after the values is an expression, so it can be the whole function body. `match` can test a literal (`0 =>`), a range (`1..=5 =>`), or bind the value to a name and add a guard (`n if n == top_floor =>`). You need a guard for the penthouse because a plain name in a pattern doesn't compare against your variable, it just matches everything. `from.abs_diff(to)` gives the distance between two `i32`s as a `u32`.

---

`floor_label`: `match floor { ... }` with arms in the same order as the table in the brief. `0` first, then the negatives (a guard `n if n < 0`, or the range `..=-1`) using `format!("B{}", -floor)`, then two guarded arms for the top floor and above it, and finally a catch-all arm that calls `.to_string()`. `travel_seconds`: match on the distance; `0..=5` is `floors * 2`, everything else is the 10 seconds for the first five floors plus one second for each floor beyond them.

<!-- stage: stretch1 -->
Write down the floors for a trip from 5 to 2 by hand. Which number comes first, which comes last, and which one is missing? For `board`, think about what must be true for the next person to be allowed in; there are two conditions.

---

`from + 1..=to` is an inclusive range you can loop over with `for`, and `Vec::new()` plus `.push()` collects the floors. A range with a start bigger than its end is simply empty, so the downward trip needs `.rev()` on a range that counts upwards. For `board`, a `while` loop with a position counter works well: `queue[i]` reads one weight and `queue.len()` tells you when you've run out of people.

---

`floors_passed`: use `if from <= to` to pick between two `for` loops: `for floor in from + 1..=to` going up, and `for floor in (to..from).rev()` going down. Note the brackets, and that `to..from` already leaves out `from` and includes `to`. `board`: keep `boarded` and `load`, both starting at zero, and loop `while boarded < queue.len() && load + queue[boarded] <= capacity`. The order of those two checks matters. Return `(boarded, load)`.

<!-- stage: stretch2 -->
Imagine riding the lift and looking at the button panel each time it reaches a floor. What do you check at every floor, and what are the two different reasons you might stop looking?

---

`loop { ... }` repeats until a `break`. Put a value after `break` and the loop evaluates to that value: `let x = loop { ... break 42; };`. Destructure the shaft with `let (bottom, top) = shaft;`. To ask whether a slice holds a value, use `requests.contains(&floor)`; the `&` is there because `contains` wants to look at the value rather than take it.

---

Keep a `let mut floor = current;`. Inside a `loop`: first add `direction` to `floor`; then if `floor` is below `bottom` or above `top`, `break current`; then if `requests.contains(&floor)`, `break floor`. Leave the semicolon off the end of the loop so its value becomes the function's return value. Moving before checking is what makes a request for the current floor not count.

<!-- stage: stretch3 -->
Split the journey into two legs: from `start` up to the top, then from the top down to the bottom. Each leg is the same routine with a different step. What do you need to remember between floors to know when you're finished?

---

Use an outer `for step in [1, -1]` and an inner `while` that moves until the lift reaches that leg's end floor. A label on the outer loop (`'run: for step in [1, -1] { ... }`) lets the inner loop end everything with `break 'run;`. You are finished when the number of floors served equals `requests.len()`. On the way down the lift passes floors it has already served, so check your served list with `.contains()` before pushing.

---

Set up `served` (a `Vec`), `travelled` (starting at 0) and `floor` (starting at `start`), and push `start` straight away if it was requested. In the inner loop, do the "am I finished?" check *first*: `if served.len() == requests.len() { break 'run; }`. Then move (`floor += step; travelled += 1;`), then serve the floor if it is requested and not already served. Checking before moving is what gives zero travel for an empty request list. After both loops, return `(served, travelled)`.
