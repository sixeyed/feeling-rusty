<!-- stage: core -->
Start with `formatted`, in the trait. All it can know about `self` is that `self.seconds()` exists, and that is enough. Everything else in this stage ends up using it.

---

Integer division and remainder split seconds into the two parts: `total / 60` and `total % 60`. The format spec `{:02}` pads a number with zeros to two digits. In `Display::fmt` you don't build a `String` and return it; you write into the formatter with the `write!` macro, which takes the same format string as `format!` and returns the `fmt::Result` that `fmt` needs.

---

`formatted` is `let total = self.seconds(); format!("{}:{:02}", total / 60, total % 60)`. `Track`'s `fmt` body is one line: `write!(f, "{} - {} ({})", self.artist, self.title, self.formatted())`. For `Playlist::seconds`, add up `t.seconds` over `self.tracks`, with a loop and a running total or with `self.tracks.iter().map(|t| t.seconds).sum()`.

<!-- stage: stretch1 -->
Nobody implements `into()` or `parse()` directly. Each is provided for you when you implement a different trait, so find out which trait is behind each one. For the parsing, write down the steps on paper first: split, check the count, split the duration, parse two numbers, check the range.

---

Implementing `From<X> for Track` gives every `X` an `.into()` that produces a `Track`. Implementing `FromStr` (which has an associated `type Err` and one method, `from_str`) is what makes `"...".parse::<Track>()` work. Useful pieces for the parsing: `split(';')`, `str::trim`, `split_once(':')`, and `ok_or` / `map_err` followed by `?`, just as at level 3.

---

`impl From<(&str, &str, u32)> for Track { fn from(parts: (&str, &str, u32)) -> Self { ... } }` can hand its three parts to `Track::new`. In `from_str`, collect `line.split(';').map(str::trim)` into a `Vec<&str>` and return `WrongFieldCount` unless its `len()` is 3. Then `fields[2].split_once(':').ok_or(ParseTrackError::BadDuration)?` gives the two halves; parse each with `.parse::<u32>().map_err(|_| ParseTrackError::BadDuration)?`, reject seconds of 60 or more, and build the track. In `add`, the body becomes `self.tracks.push(track.into())`.

<!-- stage: stretch2 -->
Each method is the same recipe: start from `self.tracks.iter()`, then decide which adapter does the job, and whether to hand back the iterator itself or collect it into something.

---

`filter` keeps items a closure says yes to; `take_while` keeps items until the first no and then stops for good; `zip` pairs two iterators up; `count` and `collect` finish the chain. A closure can use variables from around it. If the closure has to live on after the function returns, as it does inside a returned iterator, write `move` in front so it takes its own copy of what it uses. A closure can also keep and update a running total declared just outside it.

---

`tracks` is just `self.tracks.iter()`. `longer_than` is `self.tracks.iter().filter(move |t| t.seconds > seconds)`. `count_where` is `.filter(|t| predicate(t)).count()`. For `fits_in`, declare `let mut used = 0;` and use `take_while(|t| { used += t.seconds; used <= budget_seconds })`, then `collect()`. For `numbered`, `(1..).zip(&self.tracks)` gives `(number, track)` pairs to `map` through `format!("{number}. {track}")`.

<!-- stage: stretch3 -->
An iterator is a struct that remembers where it has got to, plus one method that produces the next item. What does `Alternate` need to remember between calls, and when does that change?

---

Implementing `Iterator` means choosing `type Item` and writing `fn next(&mut self) -> Option<Self::Item>`. Here the item type is whatever the inner iterators yield: `A::Item`. On each call, flip whose turn it is, ask the side whose turn it was, and if that side says `None`, ask the other side before giving up. `Option::or_else` expresses "use this, or if it's `None`, try that".

---

`new` stores both iterators and sets `first_is_next: true`. In `next`: copy the flag with `let from_first = self.first_is_next;`, flip it with `self.first_is_next = !from_first;`, then `if from_first { self.first.next().or_else(|| self.second.next()) } else { self.second.next().or_else(|| self.first.next()) }`. Flip the flag on every call, including after one side has run out; the fallback takes care of the rest.
