<!-- stage: core -->
Start with `formatted`, in the trait. All it can know about `self` is that `self.seconds()` exists, as Hire shop's `quote` only knew `daily_rate`, and that is enough. `Display` and the playlist's `formatted` both end up using it.

---

Integer division and remainder split seconds into minutes and the seconds left over. The format spec `{:02}` pads a number with zeros to two digits. `fmt` writes into the formatter with `write!`, as in Hire shop. A playlist's total is a consumer from Race results.

---

The arithmetic lives in one place: the default body of `formatted` in the trait, written once and working only from `self.seconds()`, so no `impl` block mentions minutes. `Track`'s `fmt` calls `formatted` for the time in brackets, and `impl Timed for Playlist` only supplies a total in `seconds`; the playlist's `formatted` then comes free.

<!-- stage: stretch1 -->
`.into()` and `.parse()` each come free from a trait you implement, as they did for `Rgb` in Paint mixer. For the parsing, write the steps down first: split, check the count, split the duration, parse two numbers, check the range. For `import`, think of a file as a list of lines, each of which is one `parse`.

---

`From<(&str, &str, u32)>` gives the tuple its `.into()`; `FromStr` with `type Err` gives `.parse()`. Useful pieces for `from_str`: `split(';')`, `str::trim`, `split_once(':')`, and `ok_or` or `map_err` before `?`. For `import`: `str::lines`, and Race results' `parse_times`, which collected `Result`s into one `Result`.

---

`from` can hand its three parts to `Track::new`. In `from_str`, collect the trimmed fields into a `Vec<&str>` and check its length before naming the fields; give each failure its variant with `ok_or` or `map_err`, and check the seconds against 60 after parsing. `add` only has to convert before it pushes. In `import`, the blank lines have to go before anything is parsed, or they come back as `WrongFieldCount`. Collecting the parsed lines gives you a `Result` holding the tracks; `?` on it leaves the tracks to build the `Playlist` from.

<!-- stage: stretch2 -->
Each method starts from `self.tracks.iter()`. Then decide which adapter does the job, and whether to hand back the iterator itself or finish it with a consumer.

---

`tracks` and `longer_than` are Race results' `finishers` again, and `longer_than`'s closure outlives the call, so it needs Sale day's `move`. `count_where` passes the caller's closure on through `filter`, which hands its closure a `&&Track`. `fits_in` needs an adapter that stops for good at the first no, with a closure that changes a variable it captured (`FnMut`, as in Sale day). `numbered` needs an adapter that pairs two iterators.

---

`count_where` needs a closure of your own around `predicate`, as `confirmed_bibs` had. `fits_in` is a `take_while` whose closure keeps a running count in a variable declared before the chain. `numbered` uses `zip`, with its numbers from a range with no end and its text from your `Display`.

<!-- stage: stretch3 -->
An iterator is a struct that remembers where it has got to, plus one method that produces the next item. What does `Alternate` need to remember between calls, and when does that change?

---

The impl needs `type Item`, set to the type the inner iterators yield, and `fn next(&mut self) -> Option<Self::Item>`. The `first_is_next` flag is the state: it records whose turn it is. For "this, or if it's `None`, try that", `Option` has `or_else`, which only works out the fallback when it's needed.

---

`new` sets the flag so that `first` goes first. All the logic lives in `next`. It works from the flag's value as it was before this call flips it, and it is one decision on that old value. The flip happens on every call, even after one side has run out.
