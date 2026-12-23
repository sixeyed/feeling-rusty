<!-- stage: core -->
Everything the plan knows is in one field, and its type says how big it is. Most methods are a matter of turning the brief's numbers, which count from 1, into the array's indexes, which count from 0, without letting a 0 or a number past the end through.

---

The field is a `[[Seat; SEATS]; ROWS]`, and an array repeat, `[value; SEATS]`, works because `Seat` is `Copy`. `usize::checked_sub` turns "row 0" into `None` rather than a panic, and the slice methods `get` and `get_mut` turn "past the end" into `None` too. `Iterator::zip` walks two plans side by side.

---

In `new`, start from a row of free seats and give each its number; `seat` and `book` share the same journey from two numbers to one seat, so get it right once, with `?` or `and_then` stopping at the first thing that isn't there. `merge` takes the same position in both plans at once, and the parameter's type already guarantees they match.

<!-- stage: stretch1 -->
Everything here depends only on `ROWS`, `SEATS` and the band, never on which seats are sold, so none of it needs a `self`. The work is in rewriting anything that a `const fn` can't do with the tools it can.

---

The brief's list of what a `const fn` allows is the toolkit: `while` in place of `for`, indexing in place of iterators, `match` in place of `==`. `ROWS / 3` is the size of the front and back bands, rounded down as integer division does.

---

In `new`, the array repeat is still fine; it's the numbering that needs the other kind of loop. `band` compares its row with the size of a third from each end. For `seats_in_band` and `full_house`, decide whether you count rows by walking them or work them out from the band sizes; `full_house` can lean on `band` and `price`, as long as every number it multiplies is the same type.

<!-- stage: stretch2 -->
Three separate pieces: one change to `Plan`'s definition, one trait with one impl, and one line that the compiler runs instead of the program.

---

The default is `= 12` after `SEATS`'s type. The impl is `impl<const N: usize> SeatRow for [Seat; N]`, and inside it both `N` and the method's `K` are in scope. The slice method `windows(K)` gives every run of `K` seats in a row, and an inline `const { assert!(..) }` can use `K` and `N` both.

---

In `find_block`, the `const` block comes first, and its condition is the brief's two limits on `K`, joined with `&&`. The search after it is the only part that runs with the program; walk the windows with their positions, and remember its answer is a seat number, not an index.

<!-- stage: stretch3 -->
The picker is handed a row and hands back a reference into it. The method has to read which seat that was, and then change the same row. Think about how long the picker's borrow needs to last for both of those to be allowed.

---

A higher-ranked bound, `for<'a> Fn(&'a [Seat; SEATS]) -> &'a Seat`, lets the method lend the row for as short a time as it likes. The seat's `number` is a `usize`, which is `Copy`, so reading it ends the borrow.

---

In `book_with`, order matters: get what you need out of the picker's answer before the row is borrowed mutably, and what's left is the core's `book`, inside one row. The bound goes in a `where` clause on the method.
