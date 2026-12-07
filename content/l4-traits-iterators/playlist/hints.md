<!-- stage: core -->
Start with `formatted`, in the trait. All it can know about `self` is that `self.seconds()` exists, as Hire shop's `quote` only knew `daily_rate`, and that is enough. `Display` and the playlist's `formatted` both end up using it.

---

Integer division and remainder split seconds into minutes and the seconds left over. The format spec `{:02}` pads a number with zeros to two digits. `fmt` writes into the formatter with `write!`, as in Hire shop. A playlist's total is a consumer from Race results.

---

In the trait's `formatted`, take `self.seconds()` once into a variable and build the string from its `/ 60` and its `% 60`, with the padding on the seconds only. `Track`'s `fmt` can call `self.formatted()` for the time in brackets. `Playlist::seconds` is the one method that goes through the tracks: get from each track to its length, then add up; the return type tells the consumer what type to add into.

<!-- stage: stretch1 -->
`.into()` and `.parse()` each come free from a trait you implement, as they did for `Rgb` in Paint mixer. For the parsing, write the steps down first: split, check the count, split the duration, parse two numbers, check the range. For `import`, think of a file as a list of lines, each of which is one `parse`.

---

`From<(&str, &str, u32)>` gives the tuple its `.into()`; `FromStr` with `type Err` gives `.parse()`. Useful pieces for `from_str`: `split(';')`, `str::trim`, `split_once(':')`, and `ok_or` or `map_err` before `?`. For `import`: `str::lines`, and Race results' `parse_times`, which collected `Result`s into one `Result`.

---

`from` can hand its three parts to `Track::new`. In `from_str`, collect the trimmed fields into a `Vec<&str>` and check its length before naming the fields; give each failure its variant with `ok_or` or `map_err`, and check the seconds against 60 after parsing. `add` only has to convert before it pushes. In `import`, the blank lines have to go before anything is parsed, or they come back as `WrongFieldCount`. Collecting the parsed lines gives you a `Result` holding the tracks; `?` on it leaves the tracks to build the `Playlist` from.

<!-- stage: stretch2 -->
Each method starts from `self.tracks.iter()`. Then decide which adapter does the job, and whether to hand back the iterator itself or finish it with a consumer.

---

`tracks` and `longer_than` are Race results' `finishers` again, and `longer_than`'s closure outlives the call, so it needs Sale day's `move`. `count_where` passes the caller's closure on through `filter`, which hands its closure a `&&Track`. `fits_in` needs `take_while` and a closure that changes a variable it captured; `numbered` needs `zip` and an endless range.

---

In `count_where`, wrap `predicate` in a closure of your own inside `filter`, as `confirmed_bibs` did, then count. In `fits_in`, declare a running total before the chain; the `take_while` closure adds each track's length to it and compares the new total with the budget, and `collect` gives the `Vec`. In `numbered`, the numbers come from a range with no end, paired with the tracks, and each pair becomes one line; `{}` on a track uses your `Display`.

<!-- stage: stretch3 -->
An iterator is a struct that remembers where it has got to, plus one method that produces the next item. What does `Alternate` need to remember between calls, and when does that change?

---

The impl needs `type Item`, set to the type the inner iterators yield, and `fn next(&mut self) -> Option<Self::Item>`. On each call, note whose turn it is and flip the flag for next time. Ask the side whose turn it was, and if it gives `None`, ask the other before giving up. `Option::or_else` means "this, or if it's `None`, try that", and only runs the fallback when it's needed.

---

`new` sets the flag so that `first` goes first. All the logic is in `next`, which needs the flag's old value after it has flipped it, so keep a copy before flipping. Flip it on every call, even after one side has run out; the fallback takes care of the rest. Don't use `or` for the fallback: its argument is worked out first, so it would pull an item from the other side every time and lose it.
