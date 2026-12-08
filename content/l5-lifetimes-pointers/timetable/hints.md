<!-- stage: core -->
Every field of a `Departure` is a piece of the line, so there's nothing to build. Work out what has to be true of the pieces before you hand them back. For `Timetable`, work out which of its fields borrow from the text, directly or through something else.

---

`split('|')` gives you the pieces between the bars, as slices of the line, and `trim` gives back a slice of a slice. Counting the pieces is what tells you there were exactly four. A struct field that holds a `Departure` needs its lifetime as much as a `&str` field does.

---

`parse_departure` checks the brief's three rules against the pieces `split` gives, and leaves with `None` at the first rule that fails; the `Departure` is built only once they've all passed. `Timetable` goes below `Departure`, declared the way the starter declares `Departure`, with one lifetime that both of its fields use.

<!-- stage: stretch1 -->
All three methods work from `calling_points` and `destination`, which are already slices of the text. The question is what the signatures say they're borrowed from.

---

`split(',')` and `trim` give you the calling points one by one, and `filter` can drop the empty pieces a non-stop train leaves. `find` gives the first item that passes a test, and `unwrap_or` supplies a fallback. A `Vec` has `contains`.

---

All three go in one `impl<'a> Departure<'a>` block, under the brief's signatures with `'a` where the brief writes it. `stops` and `next_stop` work through the same pieces of `calling_points`, but `next_stop` only needs the first, so it has no need to build a `Vec`. `calls_at` doesn't have to split anything itself.

<!-- stage: stretch2 -->
A timetable is a first line, then lines that are exactly what `parse_departure` already reads. Think about how a single bad line should turn into a `None` for the whole board.

---

`lines()` gives you the text's lines as slices of it, and its first `next()` is the station line. In Race results you collected `Result`s into a `Result<Vec<_>, _>`; `Option`s collect into an `Option<Vec<_>>` the same way, and it's `None` if any item was. For `trains_to`, `iter()` on the `Vec` gives `&Departure`s, and stretch 1's `calls_at` says which to keep.

---

In `parse_timetable`, the two cases hint 2 doesn't cover each have their own place: a missing station name is settled on the first line, before any departure is read, and blank lines are dealt with among the rest, before they reach `parse_departure`. `trains_to` goes in an `impl<'a> Timetable<'a>` block and hands back references into `self.departures`, so nothing is cloned.

<!-- stage: stretch3 -->
Most names need nothing, or only trimming, and neither of those needs new text. Decide first whether a name has anything to collapse; only then think about building a new one.

---

`Cow::Borrowed` wraps a `&str` you already have, and `Cow::Owned` wraps a `String` you've built. `contains("  ")` spots a double space. Splitting on single spaces leaves empty pieces wherever there was a run, and `join(" ")` on a `Vec<&str>` puts the rest back together.

---

In `tidy_name`, everything that can be borrowed is settled before anything is built: one early return of a borrowed slice, and the `String` only on the path that's left. `destinations` goes in stretch 2's `impl<'a> Timetable<'a>` block and leaves the tidying to `tidy_name`.
