<!-- stage: core -->
All three functions pick one answer out of several, and in Rust the constructs that choose are *expressions*: they produce a value. That is why none of these bodies needs `return` or a temporary variable.

`direction` is a three-way `if`. The values `1`, `-1` and `0` have no semicolons, so whichever branch runs becomes the value of the `if`, and the `if` is the last thing in the function, so it becomes the return value.

`floor_label` is a table of rules, which is what `match` is for. The arms are tried top to bottom and the first that fits wins, so the order of the table in the brief matters: `0` is tested before anything else. The interesting arm is the penthouse. You might try writing `top_floor => ...`, but a bare name in a pattern doesn't mean "equal to that variable"; it means "match anything and call it this". The compiler warns you about the unreachable arms below it. To compare against a runtime value you bind a name and add a guard: `n if n == top_floor`.

`travel_seconds` first reduces the problem to a distance. `abs_diff` gives the gap between two integers as an unsigned number, so there is no sign to worry about. Then the match uses a range pattern for the slow part of the trip.

```rust
pub fn direction(current: i32, target: i32) -> i32 {
    if target > current {
        1
    } else if target < current {
        -1
    } else {
        0
    }
}

pub fn floor_label(floor: i32, top_floor: i32) -> String {
    match floor {
        0 => String::from("G"),
        ..=-1 => format!("B{}", -floor),
        n if n == top_floor => String::from("PH"),
        n if n > top_floor => String::from("?"),
        n => n.to_string(),
    }
}

pub fn travel_seconds(from: i32, to: i32) -> u32 {
    let floors = from.abs_diff(to);
    match floors {
        0..=5 => floors * 2,
        _ => 10 + (floors - 5),
    }
}
```

Common mistakes: putting a semicolon after a branch value (the branch then produces `()` and the compiler complains about mismatched types); every arm of a `match` must produce the same type, so you can't return `"G"` from one arm and a `String` from another; and `match` must cover every possible `i32`, which is why the last arm catches everything. `(to - from).abs()` works for the distance too, but it gives an `i32` that you then have to convert.

<!-- stage: stretch1 -->
`floors_passed` looks like a one-liner until the lift goes down. A range in Rust only counts upwards: `5..2` is not an error, it is just empty, so a loop over it runs zero times and you get an empty list with no warning. The fix is to describe the same set of floors as an upward range and walk it backwards with `.rev()`.

Getting the ends right is the other half. Going up from 2 to 5 you want 3, 4, 5: start one above `from` and include `to`, which is `from + 1..=to`. Going down from 5 to 2 you want 4, 3, 2. As an upward range that is 2, 3, 4, which is `to..from`: the half-open range already includes `to` and leaves out `from`. The brackets in `(to..from).rev()` are needed, otherwise `.rev()` applies to `from` alone.

`board` has two reasons to stop: the queue runs out, or the next person is too heavy. A `while` loop states both in its condition. The order matters because `&&` stops evaluating as soon as the left side is false, so `queue[boarded]` is only read when `boarded` is a valid position. Swap them and an empty queue panics with an index out of bounds.

```rust
pub fn floors_passed(from: i32, to: i32) -> Vec<i32> {
    let mut floors = Vec::new();
    if from <= to {
        for floor in from + 1..=to {
            floors.push(floor);
        }
    } else {
        for floor in (to..from).rev() {
            floors.push(floor);
        }
    }
    floors
}

pub fn board(queue: &[u32], capacity: u32) -> (usize, u32) {
    let mut boarded = 0;
    let mut load = 0;
    while boarded < queue.len() && load + queue[boarded] <= capacity {
        load += queue[boarded];
        boarded += 1;
    }
    (boarded, load)
}
```

You could write `board` as `for weight in queue` with a `break` when the next person doesn't fit, which avoids indexing altogether; both are fine. A tempting wrong version skips the heavy passenger with `continue` and lets the people behind board, which the queue-jumping test catches. Later on you'll see that a range is an iterator and can be turned into a `Vec` directly with `(from + 1..=to).collect()`.

<!-- stage: stretch2 -->
With `for` you know what you're iterating over, and with `while` you have a single condition. Here there are two different exits with two different answers, and the checks sit in the middle of the step, after moving. That is the shape `loop` is for: repeat forever, and `break` when you have an answer.

What makes it neat is that `break` can carry a value. The loop as a whole then evaluates to that value, exactly like `if` and `match` did in the core stage. Since the loop is the last expression in the function, its value is the return value, with no extra variable holding "the result so far".

The order of the three steps inside the loop decides the edge cases. Moving first means a request for the current floor is never looked at. Checking the shaft limits before checking the requests means the lift never "finds" a request outside the building. And because the top and bottom floors are tested with `<` and `>`, they are still valid stops.

```rust
pub fn next_stop(current: i32, direction: i32, requests: &[i32], shaft: (i32, i32)) -> i32 {
    let (bottom, top) = shaft;
    let mut floor = current;
    loop {
        floor += direction;
        if floor < bottom || floor > top {
            break current;
        }
        if requests.contains(&floor) {
            break floor;
        }
    }
}
```

`let (bottom, top) = shaft;` destructures the tuple into two named variables; `shaft.0` and `shaft.1` work too but say less. `contains` takes a reference, hence `&floor`.

Every `break` in a loop must carry the same type, and a `while` or `for` loop can't carry a value at all, because they might finish without ever reaching a `break`. The alternative here is `return floor;` from inside the loop, which works because the loop is the whole function. `break` with a value earns its keep when there is more code after the loop: `let stop = loop { ... };` and then carry on using `stop`.

A different approach is to skip the simulation and scan `requests` for the closest floor on the right side. That is faster for a tall building, but you have to track "closest so far" and "found anything at all" by hand, and it is easier to get wrong.

<!-- stage: stretch3 -->
The journey is two legs that differ only in the step (`1` or `-1`) and the floor where the leg ends, so the outer loop runs over the array `[1, -1]` and an `if` expression picks the end floor. The inner loop moves one floor at a time until it gets there.

The problem is finishing early. When the last request is served the lift should park, but a plain `break` only leaves the inner `while`. The outer `for` would then start the downward leg and the travel count would be wrong. A label fixes that: `'run:` names the outer loop and `break 'run;` leaves it from any depth. Labels start with a single quote, and they work with `continue` as well.

Where the "finished?" check goes is worth some thought. Putting it at the top of the inner loop, before moving, covers three cases with one line: no requests at all, a single request for the starting floor, and the ordinary case where the last stop was served on the previous step.

```rust
pub fn sweep(start: i32, requests: &[i32], shaft: (i32, i32)) -> (Vec<i32>, u32) {
    let (bottom, top) = shaft;
    let mut served = Vec::new();
    let mut travelled = 0;
    let mut floor = start;
    if requests.contains(&floor) {
        served.push(floor);
    }
    'run: for step in [1, -1] {
        let end = if step == 1 { top } else { bottom };
        while floor != end {
            if served.len() == requests.len() {
                break 'run;
            }
            floor += step;
            travelled += 1;
            if requests.contains(&floor) && !served.contains(&floor) {
                served.push(floor);
            }
        }
    }
    (served, travelled)
}
```

The `!served.contains(&floor)` check matters on the way down, when the lift passes floors it already stopped at on the way up. Without it a floor is pushed twice, the count reaches `requests.len()` too soon, and the lift parks before the journey is finished.

The usual alternative to a labelled break is a `done` flag that the inner loop sets and the outer loop tests, which is more code and easy to forget in one place. Returning `(served, travelled)` from inside the inner loop also works here, but only because nothing happens after the loops. A real lift would turn round as soon as nothing is requested ahead of it; `next_stop` from the previous stage is the piece you'd need for that.
