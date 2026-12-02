<!-- stage: core -->
Do the mechanical part first: `cargo fmt` fixes every formatting problem in one go and makes the rest much easier to read. Then run clippy and work down the list one kind of warning at a time, re-running it as you go. Fixing one warning sometimes uncovers another.

---

Each clippy message ends with a `help:` line showing the replacement, and a link to a page about that lint. The ones here: `needless_return` (the last expression of a function is its value), `needless_range_loop` (loop over the items, not over index numbers), `ptr_arg` (take `&[i32]`, not `&Vec<i32>`), `len_zero` (`is_empty()`), `assign_op_pattern` (`+=`), `needless_bool` and `bool_comparison` (a comparison is already a `bool`), `let_and_return`, `unnecessary_cast` and `needless_borrow`. The compiler adds an unused variable of its own.

---

`dbg!(expr)` hands back the value of `expr`, so `return dbg!(total as f64 / count as f64);` becomes just `total as f64 / count as f64` as the last line of `mean`. The other three `dbg!` lines are whole statements and can simply go. Replace each `for i in 0..readings.len()` with `for &reading in readings` and use `reading` where the body said `readings[i]`. `is_frost` shrinks to the single expression `reading < 0`. In `summary`, `readings` is already a reference, so pass it on as `readings`, not `&readings`, and delete the unused `count`.

<!-- stage: stretch1 -->
Go through the file looking for every number that isn't 0 or 1 used as a plain counter. For each one, ask what it would be called if you had to say it out loud to a colleague. Notice that `10.0` appears in two different functions and has to stay in step.

---

Declare constants at the top of the file, outside any function: `pub const NAME: Type = value;`. A `static` is declared the same way with the word `static`. Unlike `let`, neither will infer its type. The table's type is `[&str; 8]`: an array of eight string slices.

---

Use `reading < FROST_POINT` in `is_frost`, `amount < DRY_DAY_LIMIT_MM` in `dry_days`, and `TENTHS_PER_DEGREE` in both `to_degrees` and `summary`. In `compass_point`, delete the local array and work out `let sector = FULL_CIRCLE / COMPASS_POINTS.len() as u32;`, which is 45. Half a sector is `sector / 2`, which is the 22. The index is `(degrees % FULL_CIRCLE + sector / 2) / sector`, wrapped with `% COMPASS_POINTS.len()` once it is a `usize`.

<!-- stage: stretch2 -->
A starting value for "the lowest so far" has to be something that any real reading will beat or equal. Is there an `i32` that no reading can be above? And for the mean, think about how big the total can get compared with the readings themselves.

---

Every integer type has `MIN` and `MAX` constants: `i32::MAX` is 2_147_483_647. Integers have a method for the distance between two values that can't overflow, `abs_diff`, and for `i32` it returns a `u32`. An `i64` has room for the sum of any realistic number of `i32`s. `f64::NAN` is the float for "there is no answer"; check for it with `.is_nan()`, because `==` never matches it.

---

In `lowest`, start with `let mut low = i32::MAX;`, and in `highest` with `i32::MIN`. In `spread`, return 0 early if `readings.is_empty()`, otherwise `highest(readings).abs_diff(lowest(readings))`, and change the return type to `u32`. In `mean`, return `f64::NAN` for an empty slice, declare `let mut total: i64 = 0;` and add `reading as i64` each time round. In `summary`, start with `if readings.is_empty() { return String::from("no readings"); }`.

<!-- stage: stretch3 -->
Add the `#![deny(missing_docs)]` line first and run `cargo build`. The errors list every item that needs a comment, with line numbers. Write for someone who can see the signature but not the body.

---

`///` documents the item that follows it. `//!` documents the thing it is inside, which at the top of `lib.rs` is the whole crate. Both are Markdown, so three backticks open and close a code block, and `cargo test` compiles and runs every code block as a small separate program. That program only sees your crate from the outside, so it needs a `use l1_weather_station::...;` line.

---

Move the `//!` block to the very top of the file, above the `#![deny(...)]` lines, and leave a `//!` line containing only three backticks before and after its example. Then add `///` comments above each of the five constants and ten functions; turning the old `// gets the lowest` into `/// Returns the lowest reading.` is the idea, but check each old comment is true first. Add fenced examples with `assert_eq!` to two functions, and run `cargo test --doc` to prove they work. Finally delete the `// TODO` line and the commented-out `compass_point`.
