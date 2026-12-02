<!-- stage: core -->
All six errors say the same thing in two dialects. `E0384` is "cannot assign twice to immutable variable" and `E0596` is "cannot borrow as mutable". In Rust, `let` makes a name for a value that will not change. That is the default because most variables never need to change, and when you read `let x = ...` you can stop worrying about what happens to `x` later. When you do want change, you say so with `mut`.

`E0384` appears where the code assigns directly (`total += steps`). `E0596` appears where a method changes the value from the inside: `push` needs to borrow the `String` mutably, which is only allowed on a `mut` variable. You'll see a lot more of the word "borrow" later; for now, read it as "use".

```rust
pub fn total_steps(week: [u32; 7]) -> u32 {
    let mut total = 0;
    for steps in week {
        total += steps;
    }
    total
}

pub fn altitude_after(mut start: u32, gain: u32, loss: u32) -> u32 {
    start += gain;
    start -= loss;
    start
}

pub fn trail_sign(name: &str, km: u32) -> String {
    let mut sign = name.to_uppercase();
    sign.push(' ');
    sign.push_str(&km.to_string());
    sign.push_str("km");
    sign
}

pub fn marker_posts(km: u32) -> Vec<u32> {
    let mut posts = Vec::new();
    let mut remaining = km;
    while remaining > 0 {
        posts.push(remaining);
        remaining -= 1;
    }
    posts
}

pub fn days_on_target(week: [u32; 7], target: u32) -> u32 {
    let mut days = 0;
    for steps in week {
        if steps >= target {
            days += 1;
        }
    }
    days
}
```

Parameters are variables too, so `mut start` is allowed. It only affects the function's own copy; the caller can't tell. Writing `start + gain - loss` and changing nothing is just as good.

`days_on_target` is the interesting one. The original had `let days = days + 1;` inside the `if`. That compiles, because a second `let` with the same name is legal: it *shadows* the first, creating a new variable that hides the old one until the end of the block. The outer `days` is never touched and the function returns 0. This is what tends to happen when someone meets `E0384` and adds `let` until the error stops. The compiler did notice: "unused variable: `days`" was the clue. Treat warnings as errors that haven't happened yet.

Shadowing is not a bad thing, as the next stage shows. It just isn't mutation.

<!-- stage: stretch1 -->
`E0308`, "mismatched types", is the error you will see more than any other. It always has the same shape: expected one type, found another, with a note saying where the expectation came from.

```rust
pub fn letters_to_carve(name: &str) -> usize {
    let name = name.trim();
    name.len()
}

pub fn round_trip_km(typed: &str) -> u32 {
    let one_way: u32 = typed.trim().parse().unwrap_or(0);
    one_way.saturating_mul(2)
}

pub fn tidy_distance(typed: &str) -> String {
    let km: f64 = typed.trim().parse().unwrap_or_default();
    format!("{km} km")
}

pub fn pace(minutes: u32, km: f64) -> f64 {
    f64::from(minutes) / km
}

pub fn total_metres(laps: u32, metres_per_lap: u32) -> u64 {
    u64::from(laps) * u64::from(metres_per_lap)
}
```

In `letters_to_carve` the variable was `mut`, but `mut` lets you change the value, never the type: a `&str` variable can't start holding a `usize`. Shadowing can. `let name = name.trim();` makes a new `name` that replaces the parameter, and it could have any type. A minimal fix is `let name = name.len(); name`; the version above just skips the extra step. Shadowing is good for exactly this: a value going through stages (raw, trimmed, parsed) where you'd otherwise invent names like `name2`.

`parse` can produce many types, so the compiler needs to be told which. Usually it works that out from how the result is used. In `round_trip_km` it knows only "some integer", and suggests `i32` as an example. Take it literally and you get a new `E0308` against the `u32` return type. In `tidy_distance` there is no clue at all, hence `/* Type */` in the suggestion: you have to know the answer is a number with a fraction.

`pace` and `total_metres` show that Rust never converts numbers behind your back. In `total_metres` the compiler suggests `(laps * metres_per_lap).into()`. That compiles, and it is wrong: the multiplication still happens in `u32`, overflows, and only then is the result widened. Convert first, multiply second. `as u64` and `as f64` work in place of `from` here.

<!-- stage: stretch2 -->
Rust is an expression language: nearly everything produces a value. A block `{ ... }` has the value of its last expression. An `if`/`else` has the value of whichever branch runs. A function body is a block, which is why functions end with a bare expression instead of `return`.

The semicolon is the off switch. `a + b` is an expression with a value; `a + b;` is a statement that works the value out and discards it. A block that ends in a statement has the value `()`, the empty tuple, Rust's way of writing "nothing".

```rust
pub fn hours_needed(km: u32, climb_m: u32) -> u32 {
    km / 5 + climb_m / 600
}

pub fn grade(climb_m: u32) -> char {
    if climb_m < 300 {
        'A'
    } else if climb_m < 800 {
        'B'
    } else {
        'C'
    }
}

pub fn water_litres(hours: u32, hot: bool) -> f64 {
    let base = hours as f64 * 0.5;
    let extra = if hot { 1.0 } else { 0.0 };
    base + extra
}

pub fn snacks(walkers: u32, hours: u32) -> u32 {
    let per_walker = {
        let bars = hours / 2;
        let fruit = 1;
        bars + fruit
    };
    walkers * per_walker
}
```

`hours_needed` gets the friendliest error in the compiler: "remove this semicolon to return this value". `snacks` has the same bug with a worse message, "cannot multiply `u32` by `()`", because the mistake is inside the block and the complaint is three lines later, where `per_walker` is used. When an error mentions `()`, walk backwards to where that value was made and look for a stray semicolon.

In `grade` every branch must have the same type, since the `if` as a whole has one type. `"B"` is a `&str` and `'B'` is a `char`. The compiler compares branches in order, so it blames `'C'` and offers to turn it into `"C"`. Following that makes two branches wrong instead of one; the return type `char` tells you which side to believe. The original kept the result in a variable and returned it on the next line, which is fine too; returning the `if` directly is tidier.

`water_litres` has `E0317`: an `if` without `else` can only have the type `()`, because when the condition is false there is nothing to produce. If you want a value out, both outcomes need one. Rust has no `?:` operator; `if`/`else` on one line does that job.

<!-- stage: stretch3 -->
Rust has no default values. A variable declared with `let x;` holds nothing until you assign to it, and the compiler checks every route through the code to make sure a value arrives before the first read. If any route misses, you get `E0381`, with the routes it is worried about marked.

```rust
pub fn finish_hour(start_hour: u32, hours: u32) -> u32 {
    if start_hour + hours >= 24 {
        start_hour + hours - 24
    } else {
        start_hour + hours
    }
}

pub fn party_label(walkers: u32) -> String {
    let size = if walkers == 1 {
        "solo"
    } else if walkers <= 6 {
        "small group"
    } else {
        "large group"
    };
    format!("{walkers} ({size})")
}

pub fn highest_point(readings: [u32; 7]) -> u32 {
    let mut highest = 0;
    for reading in readings {
        if reading > highest {
            highest = reading;
        }
    }
    highest
}

pub fn total_climb(readings: [u32; 7]) -> u32 {
    let mut climb = 0;
    let mut previous = readings[0];
    for reading in readings {
        if reading > previous {
            climb += reading - previous;
        }
        previous = reading;
    }
    climb
}
```

`finish_hour` is a scope error, `E0425`. Each `let finish` lives only until its closing bracket, so by the last line neither exists. In many languages a variable set inside an `if` is visible afterwards; in Rust the value has to come *out* of the `if`, which is the previous stage's lesson put to use.

`party_label` was nearly right. `let size;` followed by one assignment on each route is legal, and doesn't even need `mut`, because each route assigns exactly once. The bug was the missing final `else`: with seven walkers nothing was assigned. Adding that `else` branch is a complete fix. Folding it into `let size = if ...` says the same thing and makes the mistake impossible, since an `if` used as a value must have an `else`.

In the loops the compiler raised two complaints per variable. The loop assigns more than once, so `mut` is needed; and the loop might run zero times, so a starting value is needed. The compiler can't choose that value for you, and `total_climb` shows why. `climb` starts at 0, but starting `previous` at 0 turns the first reading into a climb from sea level. `readings[0]` is the honest start. Similarly, `highest = 0` is only right because altitudes here are unsigned; with signed readings you'd start from the first one.
