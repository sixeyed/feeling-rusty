A community library keeps its records in the simplest way possible: the shelf is a `Vec<String>` of titles, and each loan is a `(title, member)` pair. Someone has written the lending desk code, and the logic is fine, but it was written as if Rust had no ownership rules, so none of it compiles. Your job is to fix it. The compiler errors are the exercise: read each one properly before changing anything.

One rule for the whole challenge: `.clone()` is never the fix. Every function here can do its job by borrowing.

<!-- stage: core -->
`src/lib.rs` doesn't compile. Most of its functions take ownership of things they only need to look at, so the caller loses the shelf the first time it is counted.

Keep every function body doing what it does now, and change the parameters (plus whatever small details follow from that) so the functions have exactly these signatures:

```rust
pub fn count_titles(shelf: &[String]) -> usize
pub fn is_available(shelf: &[String], title: &str) -> bool
pub fn add_title(shelf: &mut Vec<String>, title: &str)
pub fn lend(shelf: &mut Vec<String>, loans: &mut Vec<(String, String)>, title: &str, member: &str) -> bool
pub fn summary(shelf: &[String], loans: &[(String, String)]) -> String
```

`&[String]` is a slice: a borrowed view of some `String`s in a row. A caller who has a `Vec<String>` called `shelf` passes `&shelf`, and inside the function you can call `.len()`, index it and loop over it just as you would a `Vec`. Functions that only read take a slice; functions that add or remove titles need `&mut Vec<String>`.

The caller's code should look like this, and still own everything afterwards:

```rust
let mut shelf = vec![String::from("Dune"), String::from("Emma")];
let mut loans = Vec::new();

add_title(&mut shelf, "Ulysses");
lend(&mut shelf, &mut loans, "Dune", "Asha");   // true
is_available(&shelf, "Dune");                   // false
summary(&shelf, &loans);   // "On the shelf (2): Emma, Ulysses. Out on loan: 1."
```

<!-- stage: stretch1 -->
The returns desk lives in `src/stretch1.rs`, which the compiler hasn't seen yet. Add `pub mod stretch1;` to `lib.rs`, then make it compile without changing what the functions do. The doc comment on each function says what that is.

The signatures are already right, so leave them alone:

```rust
pub fn welcome(shelf: &mut Vec<String>, title: &str) -> String
pub fn transfer(loans: &mut [(String, String)], index: usize, new_member: &str) -> String
pub fn return_all(shelf: &mut Vec<String>, loans: &mut Vec<(String, String)>, member: &str) -> usize
```

This time the problem is inside the bodies. Each one tries to change a collection while a reference into that same collection is still in use, and Rust allows either one `&mut` or any number of `&` at a time, never both. Two of the functions only need their lines put in a better order. `return_all` needs its loop rethinking.

```rust
let mut shelf = vec![String::from("Emma"), String::from("Ulysses")];
welcome(&mut shelf, "Dune");   // "Dune joins Emma and 1 others"; Dune is now last on the shelf

let mut loans = vec![
    (String::from("Dune"), String::from("Asha")),
    (String::from("Emma"), String::from("Asha")),
];
transfer(&mut loans, 1, "Ben");               // "loan 2 of 2: Emma is now with Ben"
return_all(&mut shelf, &mut loans, "Asha");   // 1; Dune is back on the shelf, Ben's loan remains
```

<!-- stage: stretch2 -->
Add `pub mod stretch2;` to `lib.rs`. Every function in `src/stretch2.rs` builds a new `String` inside the function and then tries to return a reference to it, which would be a reference to memory that is freed the moment the function returns.

There are two ways out, and you need both:

- `due_notice` creates text that didn't exist before, so it has to hand ownership of it to the caller. **Change its return type**:

  ```rust
  pub fn due_notice(title: &str, days: u32) -> String
  ```

- `longest_title` and `spine_label` return text that is already sitting in their input. **Keep their signatures** and return a reference into what you were given, with no new `String` at all:

  ```rust
  pub fn longest_title(shelf: &[String]) -> &str
  pub fn spine_label(title: &str) -> &str
  ```

The tests check the addresses, so a copy of the right text won't pass.

```rust
due_notice("Dune", 3)                        // "Dune is due back in 3 days"
longest_title(&shelf)                        // "Persuasion", borrowed from the shelf; "" if it's empty
spine_label("  The Left Hand of Darkness")   // "The Left Han": trimmed, at most 12 characters
```

Titles in this module are plain ASCII, so slicing by byte position is safe.

<!-- stage: stretch3 -->
Add `pub mod stretch3;` to `lib.rs`. This module works out late fees for loans stored as `(title, days_out)` pairs, and it muddles up the two kinds of type: small `Copy` values like `u32`, which are duplicated every time you use them, and owning values like `String`, which move.

Two functions take a `String` they only need to read. **Change them to borrow**:

```rust
pub fn catalogue_name(title: &str) -> String
pub fn fine_notice(title: &str, days_out: u32) -> String
```

The other three keep their signatures:

```rust
pub fn fine_for(days_out: u32) -> u32
pub fn total_fines(loans: &[(String, u32)]) -> u32
pub fn most_overdue(loans: &[(String, u32)]) -> &str
```

This stage is also checked with clippy, across the whole crate: `cargo clippy --all-targets -- -D warnings` must be clean. Once the code compiles, clippy will still have something to say about values being cloned that didn't need to be.

```rust
fine_for(20)                 // 120: 14 days free, then 20p a day, capped at 500
fine_notice("Dune", 20)      // "DUNE: 20 days out, fine 120p. Please return Dune."
total_fines(&loans)          // every loan's fine added up; `loans` is untouched
most_overdue(&loans)         // the title out longest, borrowed from `loans`; "" if there are none
```
