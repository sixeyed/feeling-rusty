You're writing the brain of a lift controller for an office block. Floors are plain integers: `0` is the ground floor, negative numbers are basements, and the top floor varies from building to building. There are no structs or enums yet, so everything is integers, bools and tuples, steered by Rust's control flow.

<!-- stage: core -->
Implement the three functions stubbed in `src/lib.rs`.

```rust
pub fn direction(current: i32, target: i32) -> i32
```

Which way the lift must move: `1` for up, `-1` for down, `0` if it is already at `target`.

```rust
pub fn floor_label(floor: i32, top_floor: i32) -> String
```

The text on the display. Check the rules in this order:

| Floor | Label |
|---|---|
| `0` | `G` |
| below `0` | `B` and the basement number: `-1` is `B1`, `-3` is `B3` |
| equal to `top_floor` | `PH` (the penthouse) |
| above `top_floor` | `?` |
| anything else | the floor number, e.g. `7` |

You can assume `top_floor` is at least 1.

```rust
pub fn travel_seconds(from: i32, to: i32) -> u32
```

How long a trip takes. The first five floors of a trip take 2 seconds each; after that the lift is at full speed and every further floor takes 1 second. Direction makes no difference.

```rust
direction(2, 7)        // 1
floor_label(-1, 20)    // "B1"
floor_label(20, 20)    // "PH"
travel_seconds(0, 5)   // 10
travel_seconds(0, 20)  // 25  (10 for the first five floors, then 15)
```

In Rust `if`/`else` produces a value, and so does `match`. A `match` arm can be a single number, a range such as `1..=5`, or a name with a condition attached (a *guard*): `n if n > 100 => ...`. Try to use all three here.

<!-- stage: stretch1 -->
The lift now has to actually move, and people have to get in. Add two functions to `src/lib.rs`.

```rust
pub fn floors_passed(from: i32, to: i32) -> Vec<i32>
```

Every floor the lift arrives at during the trip, in order. The destination is included, the starting floor is not. If `from` and `to` are the same the result is empty.

```rust
floors_passed(2, 5)   // [3, 4, 5]
floors_passed(5, 2)   // [4, 3, 2]
```

```rust
pub fn board(queue: &[u32], capacity: u32) -> (usize, u32)
```

`queue` holds the weights in kilograms of the people waiting, front of the queue first. They board one at a time until the next person would take the total over `capacity`; then boarding stops, even if somebody further back would have fitted. Return a tuple of how many people boarded and their combined weight.

```rust
board(&[70, 85, 60], 400)       // (3, 215)
board(&[80, 90, 300, 50], 400)  // (2, 170)
```

A `for` loop over a range suits the first function and a `while` loop suits the second. Watch out: a range only counts upwards.

<!-- stage: stretch2 -->
Passengers have pressed some buttons. Work out where the lift stops next.

```rust
pub fn next_stop(current: i32, direction: i32, requests: &[i32], shaft: (i32, i32)) -> i32
```

- `direction` is always `1` (up) or `-1` (down).
- `requests` are the floors that have been asked for, in no particular order.
- `shaft` is a tuple `(bottom, top)`: the lowest and highest floors the lift can reach.

Starting from `current`, move one floor at a time in `direction` and return the first requested floor you arrive at. A request for `current` itself doesn't count, because the lift has to move first. If you would leave the shaft without finding a requested floor, return `current`: the lift stays where it is.

```rust
next_stop(2, 1, &[9, 4, 6], (-2, 10))   // 4
next_stop(5, 1, &[1, 3, 8], (-2, 10))   // 8  (1 and 3 are behind the lift)
next_stop(5, 1, &[1, 2], (-2, 10))      // 5  (nothing above, so stay put)
```

You don't know in advance how many steps this takes, which makes it a job for `loop`. A `loop` is an expression too: `break some_value;` ends it and hands that value back, so the whole loop can be the function's result.

<!-- stage: stretch3 -->
Now run a whole journey. This is a simple-minded controller: the lift goes up to the top of the shaft, then comes back down to the bottom, stopping at requested floors as it reaches them. It parks the moment the last request has been served, wherever it happens to be.

```rust
pub fn sweep(start: i32, requests: &[i32], shaft: (i32, i32)) -> (Vec<i32>, u32)
```

Return a tuple of:

- the requested floors in the order the lift served them, and
- how many floors the lift travelled in total.

A request for `start` is served straight away, before the lift moves. You can assume every request is inside the shaft and no floor is requested twice.

```rust
sweep(0, &[5, 2, 8], (0, 10))   // ([2, 5, 8], 8)    parks at 8, never visits 9 or 10
sweep(5, &[7, 2], (0, 10))      // ([7, 2], 13)      up to 10, then down to 2
sweep(3, &[3], (0, 10))         // ([3], 0)
```

The natural shape is a loop inside a loop: an outer one for the two directions and an inner one that moves floor by floor. The catch is stopping *both* loops from inside the inner one when the last request is served. Rust lets you name a loop with a label (`'run: for ...`) and then `break 'run;` from anywhere inside it.
