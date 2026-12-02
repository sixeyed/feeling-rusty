<!-- stage: core -->
Each function comes down to choosing two positions, where the window starts and where it stops, and then borrowing that range. For `section`, work out what the two positions should be after the awkward cases are dealt with, before you slice anything. For the other two, the only thing you need to find is where the summit is.

---

`&profile[a..b]` borrows positions `a` up to but not including `b`; `&profile[..=a]` runs from the start up to and including `a`; `&profile[a..]` runs from `a` to the end. Slicing panics if `a > b` or `b > profile.len()`, so `section` has to tidy its numbers first: `end.min(profile.len())` gives the smaller of the two. An empty range such as `&profile[3..3]` is fine and gives an empty slice.

---

`section`: `let end = end.min(profile.len());` then `let start = start.min(end);` then `&profile[start..end]`. For the summit, write a small private function that returns its position: keep `let mut summit = 0;`, loop `for position in 1..profile.len()`, and move `summit` only when `profile[position] > profile[summit]` (strictly greater keeps the first of equal highs). `descent` is `&profile[summit..]`. `ascent` is `&profile[..=summit]`, but that panics on an empty profile, so return `profile` straight away if `profile.is_empty()`.

<!-- stage: stretch1 -->
Walk the trail once, remembering where the current run of rising readings began. The interesting moment is when a run ends: what tells you it has ended, and how do you know whether it was long enough to count? Don't forget the run that is still going when the trail stops.

---

You don't need to store readings anywhere, only positions: a climb is `&profile[start..end]`, and `Vec::new()` plus `push` will collect those slices. A slice is a small value that is copied freely (it's only a pointer and a length), so `let mut longest = &profile[..0];` followed later by `longest = climb;` is cheap and legal. Comparing neighbours means looking at `profile[i]` and `profile[i - 1]`; `profile.windows(2)` is a std method that hands you each neighbouring pair as a two-element slice, if you'd like to try it.

---

`climbs`: `let mut start = 0;` then `for end in 1..=profile.len()`. A run ends at `end` when `end == profile.len()` (the trail is over) or `profile[end] <= profile[end - 1]` (not higher). Check the two conditions in that order, joined with `||`, so the second is never evaluated past the end. When a run ends, push `&profile[start..end]` if `end - start >= 2`, then set `start = end`. `longest_climb`: start with the empty slice `&profile[..0]`, loop over `climbs(profile)`, and replace your best only when `climb.len()` is strictly greater, which keeps the earliest of equal lengths.

<!-- stage: stretch2 -->
`copy_reversed` is a loop with a bit of arithmetic: for a reading at position `i` of `from`, which position of `to` does it belong in? `mirror` is where the borrow checker joins in. You need the first half read-only and the second half writable at the same moment, and they are parts of the same slice. For `add_return_leg`, think about what a `push` might do to the memory a slice is looking at.

---

`&profile[..half]` and `&mut profile[half..]` can't exist together: the compiler sees one shared and one mutable borrow of `profile` and doesn't look at the ranges. `profile.split_at_mut(mid)` is the std answer: it gives back two `&mut` slices, everything before `mid` and everything from `mid` on, which the compiler knows can't overlap. In `add_return_leg`, a `Vec` that runs out of room moves all its readings to a bigger block of memory, so Rust won't let any slice of the `Vec` stay alive across a `push`. Loop over positions (plain numbers, not borrows) and read one reading at a time.

---

`copy_reversed`: `for position in 0..from.len()`, with `to[to.len() - 1 - position] = from[position];`. `mirror`: `let half = profile.len() / 2;` then `let (out, back) = profile.split_at_mut(profile.len() - half);`, which leaves any middle reading at the end of `out`; then `copy_reversed(&out[..half], back);`. `add_return_leg`: start with `let mut position = profile.len().saturating_sub(1);` (the turnaround, or 0 for an empty trail) and loop `while position > 0`: subtract 1, copy the reading out with `let reading = profile[position];`, then `profile.push(reading);`. The pushes go on the end, so they never disturb the positions you are still reading.

<!-- stage: stretch3 -->
The plan is the same as for the elevation readings: find the positions, then borrow the range. The difference is that positions in a `&str` are byte offsets, and you should only ever cut at an offset the standard library handed you. For `waypoint`, you don't need to count commas across the whole line: think about throwing away one name at a time.

---

`line.find(',')` returns an `Option<usize>`: `Some(offset)` of the first comma, or `None`. That offset is always a safe place to cut, and a comma is one byte long, so `&line[..offset]` and `&line[offset + 1..]` are the text either side of it. A `&str` variable can be re-pointed at a smaller piece of itself: `rest = &rest[offset + 1..];`. For `short_name`, `name.char_indices()` gives `(byte_offset, character)` pairs, one per character, so it can tell you the byte offset at which character number `max_chars` starts.

---

`first_waypoint`: `match line.find(',')`, returning `(&line[..comma], &line[comma + 1..])` for `Some(comma)` and `(line, &line[line.len()..])` for `None`. `waypoint`: `let mut rest = line;`, then `for _ in 0..n` match on `rest.find(',')`: `Some(comma)` moves `rest` past the comma, `None` means there aren't enough names, so `return ""`. After the loop the answer is the first name in `rest`, which `first_waypoint(rest)` already knows how to find. `short_name`: loop `for (offset, _) in name.char_indices()` while counting characters seen; when the count reaches `max_chars`, return `&name[..offset]`; if the loop finishes, return `name`. `name.char_indices().nth(max_chars)` does the counting for you and gives an `Option` to match on.
