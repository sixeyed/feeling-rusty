<!-- stage: core -->
Each test that doesn't build is a message from the compiler as another crate's author would see it. Read which line each error points at, and ask what that caller should have been told about the item it uses.

---

`#[must_use = "..."]`, `#[deprecated(since = "...", note = "...")]` and `#[non_exhaustive]` are the three for the tests. For the `clippy` check, clippy's own help says which word replaces `allow`, and that a `reason = "..."` goes after the lint's name.

---

Three of the changes are one line each, above `check`, above `is_smoky` and above `enum Alert` in `src/alarm.rs`. The other two are in `src/reading.rs`, on the `celsius_tenths` field and on `from_frame`: the lint inside each stays the same, and the reason says why that lint is meant to fire there, which a later reader can't tell from the code.

<!-- stage: stretch1 -->
There are two builds to think about now. Which lines of the library should exist in only one of them, and what tells cargo that the name `celsius` means anything?

---

A cargo feature, declared in the `[features]` table, and the `cfg` attribute with a `feature` condition on each item that the feature adds.

---

The feature goes in `Cargo.toml`, and not in `default`. The two methods go in the `impl` blocks they belong to, `Reading`'s and `Alarm`'s, each with the `cfg` attribute above it. `heat_limit_c` can lean on a method `Alarm` already has rather than set the field itself.

<!-- stage: stretch2 -->
Four builds, four jobs. Which parts of this stage need code that's missing from some builds, and which only need to know which build they're in?

---

The `cfg!` macro gives a `bool` for `build_info`. The `debug_assertions` condition on a `cfg` attribute removes things from a release build. `cfg_attr` takes a condition and an attribute, and applies the attribute only when the condition holds; `not(...)` turns a condition round. The `test` condition marks a module only unit tests build.

---

In `src/alarm.rs`, the field, the line in `new` that sets it and the call in `check` each carry the same `cfg`; the comparison itself is easiest in a small private method of its own that carries it too. In `src/reading.rs`, the attribute on `celsius_tenths` keeps the `expect` you already have, now wrapped so that it only applies in the build where the field is unread, and the `tests` module goes at the bottom, bringing in the private function from its parent module.

<!-- stage: stretch3 -->
A hook is a closure that lives on after `report_crashes` returns, and runs on whichever thread panics. What does it need to own, and what has to happen to the old hook so that it can still run, and then come back?

---

`panic::take_hook` and `panic::set_hook` for the swap, `catch_unwind` for the work, and `Arc` to share the old hook between your hook and the line that puts it back. In `crash_line`, `location()`, `payload_as_str()` and `Backtrace::capture().status()` give the three parts.

---

In `crash_line`, each of the three parts is an `Option` or a status with a fallback the brief names, and the backtrace's `match` needs its `_` arm. In `report_crashes` the thinking is about ownership: the old hook goes into one `Arc` held in two places, and the closure you give `set_hook` owns its own clones of that `Arc` and of the log. The brief's order of events settles the rest.
