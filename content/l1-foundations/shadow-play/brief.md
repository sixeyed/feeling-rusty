A friend has written the helper functions for a hill-walking log: steps, distances, trail signs, packing lists. The logic is all there and the doc comment above each function says what it should do, but the code was written by someone thinking in another language, and the Rust compiler rejects it. Your job is to get it compiling without changing what the functions are meant to do. The compiler's messages are the teaching material here: read each one all the way through before you touch the code.

<!-- stage: core -->
Open `src/lib.rs` and run `cargo build` (or `cargo test --test core`). You'll get a list of errors about things that are not allowed to change. Fix them.

Rules for this and every later stage: keep the function names, parameters and return types as they are, and keep the behaviour described in each doc comment. The tests check the behaviour, so deleting the awkward lines won't get you through.

The functions the tests call:

```rust
pub fn total_steps(week: [u32; 7]) -> u32
pub fn altitude_after(start: u32, gain: u32, loss: u32) -> u32
pub fn trail_sign(name: &str, km: u32) -> String
pub fn marker_posts(km: u32) -> Vec<u32>
pub fn days_on_target(week: [u32; 7], target: u32) -> u32
```

```rust
trail_sign("Tarn Hows", 3)   // "TARN HOWS 3km"
marker_posts(3)              // [3, 2, 1]
```

One warning in advance: when the errors are gone, one test will still fail. Somebody has already "fixed" `days_on_target` in a way that made the compiler error go away without making the function work. The compiler still has something to say about it, as a warning rather than an error.

<!-- stage: stretch1 -->
There is more code in `src/stretch1.rs`, but the crate doesn't know about it yet. Add this line near the top of `src/lib.rs`, under the comment block:

```rust
pub mod stretch1;
```

Build again and a new set of errors appears, this time about types: a variable asked to hold two different kinds of value, numbers the compiler can't pick a type for, and sums that mix types. Make the file compile without changing what the functions are meant to do.

```rust
pub fn letters_to_carve(name: &str) -> usize
pub fn round_trip_km(typed: &str) -> u32
pub fn tidy_distance(typed: &str) -> String
pub fn pace(minutes: u32, km: f64) -> f64
pub fn total_metres(laps: u32, metres_per_lap: u32) -> u64
```

```rust
letters_to_carve("  Cat Bells ")   // 9
tidy_distance(" 7.50 ")            // "7.5 km"
total_metres(200, 40_000_000)      // 8_000_000_000
```

The compiler suggests a fix for several of these errors. The suggestions are a good place to start, but the compiler doesn't know what the function is for, so check each one against the doc comment before you accept it.

<!-- stage: stretch2 -->
Add the next module to `src/lib.rs`:

```rust
pub mod stretch2;
```

`src/stretch2.rs` plans a walk: how long it takes, how hard it is, what to carry. Every error in it comes from the same idea, that in Rust a block of code and an `if` both produce a value, and a semicolon changes what that value is. Make it compile without changing what the functions are meant to do.

```rust
pub fn hours_needed(km: u32, climb_m: u32) -> u32
pub fn grade(climb_m: u32) -> char
pub fn water_litres(hours: u32, hot: bool) -> f64
pub fn snacks(walkers: u32, hours: u32) -> u32
```

```rust
hours_needed(10, 600)   // 3
grade(450)              // 'B'
water_litres(4, true)   // 3.0
snacks(4, 6)            // 16
```

<!-- stage: stretch3 -->
Add the last module to `src/lib.rs`:

```rust
pub mod stretch3;
```

`src/stretch3.rs` looks back over a walk. Its variables are declared in one place and given their values somewhere else, and the compiler is not convinced they always get one. Make it compile without changing what the functions are meant to do. For two of these functions you'll have to decide what a variable's starting value should be, and the doc comments are there to help you choose.

```rust
pub fn finish_hour(start_hour: u32, hours: u32) -> u32
pub fn party_label(walkers: u32) -> String
pub fn highest_point(readings: [u32; 7]) -> u32
pub fn total_climb(readings: [u32; 7]) -> u32
```

```rust
finish_hour(22, 5)    // 3
party_label(4)        // "4 (small group)"
total_climb([100, 150, 120, 300, 300, 250, 400])   // 380
```
