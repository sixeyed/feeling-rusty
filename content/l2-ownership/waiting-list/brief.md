A walk-in clinic keeps its waiting list in a `Vec`, front of the queue first. The front desk code is finished and it does the right things in the right order, but it was written by someone who hadn't met the borrow checker, and none of it compiles. Your job is to get it through. The compiler errors are the exercise: read each one to the end, including the notes and the `help:` lines, before you change anything.

One rule for the whole challenge: don't reach for `.clone()`. The compiler will suggest it more than once, and each time there is a way to rearrange the code so that nothing is copied. Several tests check that the very same `String`s come out as went in.

<!-- stage: core -->
`src/lib.rs` works on a list of names, a `Vec<String>`. It has three functions, and each one loses track of who owns a name or a list. The signatures are right, so leave them alone and fix the bodies:

```rust
pub fn call_next(queue: &mut Vec<String>) -> String
pub fn join_all(queue: &mut Vec<String>, party: Vec<String>) -> usize
pub fn into_groups(queue: Vec<String>, size: usize) -> Vec<Vec<String>>
```

The doc comment on each function says what it should do. Notice that every one of them is meant to *move* names from one place to another: out of the list, into the list, into groups. Moving is the right idea here. The job is to move each value exactly once, at a moment when you are allowed to.

```rust
let mut queue = vec![String::from("Asha"), String::from("Ben")];

call_next(&mut queue);        // "Asha"; the list is now ["Ben"]
join_all(&mut queue, party);  // 2, if two people were in the party; they are now at the back
into_groups(queue, 2);        // [["Ben", "Chidi"], ["Dana"]] for a list of three
```

<!-- stage: stretch1 -->
The clinic starts telling people how long they will wait, so from here on each entry is a `(name, minutes)` pair and the list is a `Vec<(String, u32)>`. That code is in `src/stretch1.rs`, which the compiler hasn't seen yet. Add this to `lib.rs`:

```rust
pub mod stretch1;
```

The crate stops compiling again, core tests included, until the new module is fixed. The signatures stay as they are:

```rust
pub fn move_up(queue: &mut Vec<(String, u32)>, limit: u32) -> usize
pub fn admit(queue: &mut Vec<(String, u32)>, arrivals: Vec<String>) -> String
pub fn no_overtaking(queue: &mut [(String, u32)], index: usize) -> usize
```

Each function keeps a reference into the list alive while it changes the list. All three need a different way out: one needs a different kind of loop, one needs a line in a different place, and one shouldn't be holding a reference at all.

```rust
// queue: [("Asha", 10), ("Ben", 70), ("Chidi", 20)]
move_up(&mut queue, 60);         // 1; Ben is now first, then Asha, then Chidi
admit(&mut queue, arrivals);     // "Ben is next of 5" after two arrivals, who wait 30 and 40
no_overtaking(&mut queue, 0);    // 4; everyone behind Ben with a shorter wait now waits 70
```

<!-- stage: stretch2 -->
Add the next module to `lib.rs`:

```rust
pub mod stretch2;
```

`src/stretch2.rs` rearranges the list, and every function in it tries to hold two `&mut` references into the same list at once. Rust allows one. Keep the signatures:

```rust
pub fn swap_places(queue: &mut [(String, u32)], a: usize, b: usize)
pub fn merge(queue: &mut Vec<(String, u32)>, keep: usize, gone: usize)
pub fn restagger(queue: &mut [(String, u32)], gap: u32)
```

Reordering lines won't be enough this time. For each function, work out which of the two references you can do without: because a method on the list does the job for you, because you can take a value out of the list and own it, or because all you needed from the other entry was a number.

`swap_places` is checked for copies: the two name `String`s must change places, not be cloned.

```rust
// queue: [("Asha", 10), ("Ben", 20), ("Chidi", 30)]
swap_places(&mut queue, 0, 2);   // [("Chidi", 10), ("Ben", 20), ("Asha", 30)]
merge(&mut queue, 0, 1);         // [("Chidi & Ben", 20), ("Asha", 30)]
restagger(&mut queue, 15);       // [("Chidi & Ben", 20), ("Asha", 35)]
```

<!-- stage: stretch3 -->
Add the last module to `lib.rs`:

```rust
pub mod stretch3;
```

`src/stretch3.rs` has no borrowing problems. Its variables are declared with a bare `let name;` and given their values later, inside a loop or a branch, and the compiler has to be sure that a variable holds a value on *every* route to the place it is read, and that a variable without `mut` is only ever given one. It won't run your loop or work out your conditions to decide; it only looks at the shape of the code. Keep the signatures:

```rust
pub fn slot_in(queue: &mut Vec<(String, u32)>, name: &str, minutes: u32) -> usize
pub fn wait_band(queue: &[(String, u32)], index: usize) -> String
pub fn longest_wait(queue: &[(String, u32)]) -> String
```

For one of these you have to decide what the variable's starting value should be. The doc comment tells you.

This stage is also checked with clippy, across the whole crate: `cargo clippy --all-targets -- -D warnings` must be clean. Clippy has an opinion about variables that are declared on one line and assigned later when they didn't need to be.

```rust
// queue: [("Asha", 10), ("Ben", 30)]
slot_in(&mut queue, "Chidi", 20);   // 1; Chidi goes in between Asha and Ben
slot_in(&mut queue, "Dana", 50);    // 3; nobody waits longer, so Dana goes at the back
wait_band(&queue, 1);               // "Chidi: medium wait"
longest_wait(&queue);               // "Dana has the longest wait: 50 minutes"
```
