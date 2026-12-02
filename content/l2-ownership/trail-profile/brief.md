A walking club records each trail as an elevation profile: a `Vec<i32>` of heights in metres, one reading every hundred metres, in walking order. The club's tools keep asking for pieces of that data (the way up, the longest climb, a waypoint's name), and a long trail has thousands of readings, so nobody wants a copy made for every question. You'll answer with slices: borrowed views that point into the caller's own data.

One rule for the whole challenge: nothing you return is a copy. No `to_vec()`, no `to_string()`, no `clone()`. The tests compare memory addresses to make sure.

<!-- stage: core -->
A slice such as `&[i32]` is two numbers: where the first element lives, and how many elements there are. It owns nothing. `&profile[2..5]` makes one that covers positions 2, 3 and 4 of `profile`, and a function that takes a slice can return a smaller slice of it: the caller gets back a window onto readings they already own.

Implement the three stubbed functions in `src/lib.rs`.

```rust
pub fn section(profile: &[i32], start: usize, end: usize) -> &[i32]
```

The readings from position `start` up to, but not including, position `end`. It must never panic: an `end` past the end of the trail is pulled back to the end, and if that leaves nothing between `start` and `end`, the result is empty.

```rust
pub fn ascent(profile: &[i32]) -> &[i32]
```

The walk up: everything from the start of the trail to the summit, summit included. The summit is the highest reading; if the highest value appears more than once, it is the first of them.

```rust
pub fn descent(profile: &[i32]) -> &[i32]
```

The walk down: everything from the summit to the end of the trail, summit included. So the summit reading appears in both views.

```rust
let profile = vec![310, 340, 420, 400, 515, 480, 515, 290];
section(&profile, 2, 5)     // [420, 400, 515]
section(&profile, 6, 100)   // [515, 290]
section(&profile, 5, 2)     // []
ascent(&profile)            // [310, 340, 420, 400, 515]
descent(&profile)           // [515, 480, 515, 290]
```

An empty trail has an empty ascent and an empty descent.

<!-- stage: stretch1 -->
Walkers want to know where the hard work is. A *climb* is a run of two or more readings in a row, each one higher than the one before. A level step or a drop ends a climb, and the reading that ended it can be the start of the next one.

```rust
pub fn climbs(profile: &[i32]) -> Vec<&[i32]>
```

Every climb on the trail, in walking order. The `Vec` is new, but what it holds is slices: each entry is a view into `profile`, so a trail of ten thousand readings with three climbs costs three pointer-and-length pairs, not a copy of any reading.

```rust
pub fn longest_climb(profile: &[i32]) -> &[i32]
```

The climb with the most readings. If several are equally long, the earliest. If the trail never climbs, an empty slice.

```rust
let profile = vec![310, 340, 420, 400, 515, 480, 490, 500, 530, 290];
climbs(&profile)          // [[310, 340, 420], [400, 515], [480, 490, 500, 530]]
longest_climb(&profile)   // [480, 490, 500, 530]
climbs(&[100, 200, 200, 300])   // [[100, 200], [200, 300]]
climbs(&[90, 80, 80, 10])       // no climbs: an empty Vec
```

<!-- stage: stretch2 -->
So far every slice has been read-only. A `&mut [i32]` is the other kind: a view that lets you change the readings it covers, in place, in whoever's `Vec` they live in. It can cover a whole `Vec` or just part of one (`&mut profile[2..6]`), and it can change values but never the length.

The club wants out-and-back trails, where you walk to a point and return the same way. Add three functions.

```rust
pub fn copy_reversed(from: &[i32], to: &mut [i32])
```

Writes the readings in `from` into `to` back to front: the first reading of `from` lands in the last place of `to`, and so on. You can assume `to` is at least as long as `from`; the tests always make them the same length.

```rust
pub fn mirror(profile: &mut [i32])
```

Makes the second half of the section a mirror image of the first half. With an odd number of readings the middle one is left alone; with none or one, nothing happens. `mirror` must do its work by calling `copy_reversed`, which means handing it the first half to read and the second half to write, both at once. Try the obvious way first and read what the compiler says about it.

```rust
pub fn add_return_leg(profile: &mut Vec<i32>)
```

Turns a one-way trail into an out-and-back by pushing the readings on again in reverse order. The last reading is the turnaround point and isn't repeated. This one takes `&mut Vec<i32>`, not a slice, because the trail gets longer. A trail of none or one readings is left as it is.

```rust
let mut to = vec![0, 0, 0];
copy_reversed(&[1, 2, 3], &mut to);   // to is [3, 2, 1]

let mut profile = vec![100, 200, 300, 0, 0, 0];
mirror(&mut profile);                 // [100, 200, 300, 300, 200, 100]

let mut profile = vec![5, 5, 10, 20, 0, 0, 5];
mirror(&mut profile[2..6]);           // [5, 5, 10, 20, 20, 10, 5]

let mut profile = vec![310, 420, 515];
add_return_leg(&mut profile);         // [310, 420, 515, 420, 310]
```

<!-- stage: stretch3 -->
Each trail also comes with its waypoint names on one line, separated by commas:

```
Trailhead,Birch Hollow,Col de l'Épine,Summit
```

A `&str` is a slice too: a pointer and a length into somebody's text, with the length counted in bytes. Everything from the earlier stages carries over, with one catch. Text is stored as UTF-8, where a character can take more than one byte (`É` takes two), and slicing a `&str` in the middle of a character panics. Add three functions that return pieces of the line without copying any text.

```rust
pub fn first_waypoint(line: &str) -> (&str, &str)
```

Splits the line at its first comma and returns two views: the first name, and everything after the comma. The comma itself is in neither. If there is no comma, the whole line is the name and the rest is empty.

```rust
pub fn waypoint(line: &str, n: usize) -> &str
```

The name at position `n`, counting from 0. If the line has fewer names than that, an empty string. A name can itself be empty, as in `"Ford,,Ridge"`.

```rust
pub fn short_name(name: &str, max_chars: usize) -> &str
```

For signposts with limited room: the first `max_chars` characters of the name, or the whole name if it has no more than that. It counts characters, not bytes, and must not panic on accented names.

```rust
let line = "Trailhead,Birch Hollow,Col de l'Épine,Summit";
first_waypoint(line)                 // ("Trailhead", "Birch Hollow,Col de l'Épine,Summit")
first_waypoint("Summit")             // ("Summit", "")
waypoint(line, 1)                    // "Birch Hollow"
waypoint(line, 9)                    // ""
short_name("Birch Hollow", 5)        // "Birch"
short_name("Col de l'Épine", 10)     // "Col de l'É"
```
