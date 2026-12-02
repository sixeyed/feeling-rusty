<!-- stage: core -->
A `&[i32]` is a pointer to the first element and a count of elements. Making one never touches the readings: `&profile[2..5]` computes "start two elements in, length three" and hands that back. So each of these functions is really a calculation of two positions, followed by one borrow.

Look at the signatures. Each takes one reference and returns one, and Rust reads that as "the result borrows from `profile`". That is why the caller can keep using the returned slice for as long as their `Vec` is alive and unchanged, and why you could not return a slice of a `Vec` built inside the function even if you wanted to: it would be freed on return, the dangling reference you met in the last challenge.

`section` has to be panic-proof, and slicing panics if the range runs backwards or past the end. Clamping `end` to the length and then `start` to `end` makes every input a valid range, and an empty range is a perfectly good empty slice.

```rust
pub fn section(profile: &[i32], start: usize, end: usize) -> &[i32] {
    let end = end.min(profile.len());
    let start = start.min(end);
    &profile[start..end]
}

fn summit_position(profile: &[i32]) -> usize {
    let mut summit = 0;
    for position in 1..profile.len() {
        if profile[position] > profile[summit] {
            summit = position;
        }
    }
    summit
}

pub fn ascent(profile: &[i32]) -> &[i32] {
    if profile.is_empty() {
        return profile;
    }
    &profile[..=summit_position(profile)]
}

pub fn descent(profile: &[i32]) -> &[i32] {
    &profile[summit_position(profile)..]
}
```

`ascent` and `descent` share a private helper, which returns a position, not a reading. A position is what you need to slice with, and tracking it avoids inventing a starting "highest so far" value. The `>` keeps the first of equal highs.

The one trap is the empty trail. `summit_position` returns 0 for it, and `&profile[0..]` is a legal empty slice, so `descent` needs no special case. But `..=0` means "up to and including position 0", which doesn't exist, so `ascent` checks first.

The standard library has a panic-free slicing method too: `profile.get(start..end)` gives `Some(slice)` or `None`. It is the right tool when a bad range is the caller's mistake and you want to tell them so; here the brief asked for clamping instead.

Two views of the same data can overlap, as the ascent and descent do at the summit. Any number of shared borrows can exist at once, and the test checks that both really do point at the same reading in memory.

<!-- stage: stretch1 -->
The new idea is in the return type: `Vec<&[i32]>`. The vector is freshly allocated and owned by whoever receives it, but its elements are borrowed views. Three climbs cost three pointer-and-length pairs however long the climbs are. The compiler still tracks the borrow through the `Vec`: the caller can't change or drop the profile while that list of climbs is in use.

Finding the climbs is a single pass that remembers where the current run began. A run ends at position `end` when the reading there is not higher than the one before, or when there is no reading there at all because the trail is over. Letting the loop run to `profile.len()` inclusive handles that second case in the same branch, which is how the climb that reaches the end of the trail gets recorded. The order of the two tests matters: `||` stops at the first true condition, so `profile[end]` is never read when `end` is past the end.

```rust
pub fn climbs(profile: &[i32]) -> Vec<&[i32]> {
    let mut found = Vec::new();
    let mut start = 0;
    for end in 1..=profile.len() {
        if end == profile.len() || profile[end] <= profile[end - 1] {
            if end - start >= 2 {
                found.push(&profile[start..end]);
            }
            start = end;
        }
    }
    found
}

pub fn longest_climb(profile: &[i32]) -> &[i32] {
    let mut longest = &profile[..0];
    for climb in climbs(profile) {
        if climb.len() > longest.len() {
            longest = climb;
        }
    }
    longest
}
```

Setting `start = end` on a level step or a drop means the reading that broke one run begins the next, which is what makes `[100, 200, 200, 300]` two climbs.

`longest_climb` shows that a slice is an ordinary small value. `longest` is a `mut` variable holding a view; assigning `climb` to it copies a pointer and a length and nothing else. It starts as `&profile[..0]`, an empty view at the front of the profile, so "no climbs" needs no special case, and `>` keeps the earliest of equal lengths. The function returns one of the views after the `Vec` that held them is gone, and that's fine: the views borrow from `profile`, not from the `Vec`.

A common mistake is to build each climb as a `Vec<i32>` by pushing readings. It gives the right numbers and fails the address checks, and it is also more code. If you'd rather not index neighbours by hand, `profile.windows(2)` yields each adjacent pair as a two-element slice.

<!-- stage: stretch2 -->
`&mut [i32]` is a view you can write through. `copy_reversed` takes one of each kind: it may read `from` and change `to`, and the signature tells the caller exactly that.

```rust
pub fn copy_reversed(from: &[i32], to: &mut [i32]) {
    for position in 0..from.len() {
        to[to.len() - 1 - position] = from[position];
    }
}

pub fn mirror(profile: &mut [i32]) {
    let half = profile.len() / 2;
    let (out, back) = profile.split_at_mut(profile.len() - half);
    copy_reversed(&out[..half], back);
}

pub fn add_return_leg(profile: &mut Vec<i32>) {
    let mut position = profile.len().saturating_sub(1);
    while position > 0 {
        position -= 1;
        let reading = profile[position];
        profile.push(reading);
    }
}
```

The obvious `mirror` is `copy_reversed(&profile[..half], &mut profile[half..])`, and the compiler rejects it: "cannot borrow `*profile` as mutable because it is also borrowed as immutable". The two ranges don't overlap, but the borrow checker doesn't reason about index arithmetic. It sees `profile` borrowed shared and mutably at once, and the rule is one writer or many readers. `split_at_mut` is how you tell it the halves are separate: it consumes the one `&mut` and returns two that are guaranteed not to overlap. Splitting at `len - half` rather than `half` puts an odd middle reading at the end of `out`, where `&out[..half]` skips it. With zero or one readings `half` is 0 and nothing is copied.

Because `mirror` takes a slice, not a `Vec`, the caller chooses how much of the trail it sees. `mirror(&mut profile[2..6])` rewrites four readings in the middle of someone's vector and can't touch the rest.

`add_return_leg` needs the `Vec` itself, because a slice can't change length. The tempting version is to take `let out = &profile[..];` and push each of its readings in reverse. That fails with the same error message, and here the rule is protecting you from a real bug: when a `Vec` runs out of capacity, `push` moves every element to a bigger allocation, and `out` would be left pointing at freed memory. The fix is to hold nothing across the push. A position is only a number; `profile[position]` copies one `i32` out, the borrow ends on that line, and then the push is free to move things. `saturating_sub(1)` stops at 0 for an empty trail instead of overflowing.

Writing `profile.push(profile[position])` on one line compiles as well; the two-step version just makes the order of events visible. With iterator tools the loop becomes `for position in (0..turnaround).rev()`.

<!-- stage: stretch3 -->
`&str` is the same kind of thing as `&[i32]`: a pointer and a length, here measured in bytes of UTF-8 text. Returning `(&str, &str)` works just like returning one slice; both halves of the tuple borrow from `line`.

```rust
pub fn first_waypoint(line: &str) -> (&str, &str) {
    match line.find(',') {
        Some(comma) => (&line[..comma], &line[comma + 1..]),
        None => (line, &line[line.len()..]),
    }
}

pub fn waypoint(line: &str, n: usize) -> &str {
    let mut rest = line;
    for _ in 0..n {
        match rest.find(',') {
            Some(comma) => rest = &rest[comma + 1..],
            None => return "",
        }
    }
    let (name, _) = first_waypoint(rest);
    name
}

pub fn short_name(name: &str, max_chars: usize) -> &str {
    match name.char_indices().nth(max_chars) {
        Some((offset, _)) => &name[..offset],
        None => name,
    }
}
```

The rule that keeps string slicing safe is to cut only at offsets the standard library gave you. `find` returns the byte offset where the comma starts, and a comma is exactly one byte, so `comma` and `comma + 1` are both character boundaries whatever accented letters surround them. That is why `waypoint` gets `"Col de l'Épine"` right without ever thinking about `É`.

`waypoint` narrows a view instead of counting across the whole line. `rest` starts as the full line and is re-pointed past one comma per step; nothing is copied, the window just shrinks from the left. Running out of commas early returns `""`. A string literal is stored in the program itself and lives for ever, so it can stand in wherever a borrowed `&str` is expected. In `first_waypoint` the empty rest is `&line[line.len()..]`, an empty view at the end of the line; `""` would pass there too.

`short_name` is where byte offsets and character counts part company. `&name[..max_chars]` works on `"Birch Hollow"` and panics on `"Col de l'Épine"` with 10, because byte 10 is the second half of `É`. `char_indices` walks the text giving each character's starting byte, and `.nth(max_chars)` picks out character number `max_chars`: if there is one, its offset is where to stop; if not, the name is short enough already. The same thing by hand:

```rust
let mut seen = 0;
for (offset, _) in name.char_indices() {
    if seen == max_chars {
        return &name[..offset];
    }
    seen += 1;
}
name
```

The last test chains two calls, `short_name(waypoint(&line, 2), 3)`, and checks the result still points into the original line. Views of views are still views of the one `String`.
