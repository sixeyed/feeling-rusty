<!-- stage: core -->
Every method gives away something the barrier must go on having: a slot, a screen, a log. For each one, ask what should be left behind when the value comes out: nothing, a particular value, an empty one, or the other barrier's.

---

`mem::take` leaves the type's default behind, `mem::replace` leaves the value you hand it, and `mem::swap` leaves the other place's value. For an `Option`, its own `take` and `replace` methods do the first two, and are what most Rust code uses on one.

---

In `insert`, read the ticket's number for the log before the ticket goes into the slot, because after that it's been moved; what the slot held before is the return value. In `return_ticket`, take from the slot first and log only if something came out. `show`, `collect_log` and `swap_logs` each need one call on the field, with the tool whose leftover is what the brief says the barrier keeps.

<!-- stage: stretch1 -->
The barrier has to close on every way out of a block: the end, an early `return`, an explicit drop. Don't look for something to put on each path; look for the one thing that happens on all of them.

---

`impl Drop for` a type runs its `drop(&mut self)` whenever a value of that type is dropped. A guard that keeps a `&mut Barrier` can reach the barrier's log from inside `drop`. A struct with a reference in it needs a lifetime parameter, as Timetable's `Departure<'a>` did.

---

`open` writes its log line and returns a `Passage` that holds the `self` it was given. `hold`, in an `impl` for `Passage<'_>`, does the same with the passage's barrier, putting it straight into the `Hold` rather than moving it into a local first, which is E0507. Each guard's `drop` writes the one line the brief gives it, and there's no `close` method anywhere.

<!-- stage: stretch2 -->
Treat each state as a type of its own, and decide which of them each method belongs to. A method that only exists in one state can only be called in that state.

---

Unit structs for the states, a generic `Barrier<State>`, and an `impl` block for one concrete type, `impl Barrier<Closed>`, the way Hire shop's bound picked out some fleets. The transitions take `self` by value. A doc test that must not compile is a ```` ```compile_fail ```` block in a `///` comment.

---

`open` goes in the `impl` for `Barrier<Closed>`, `close` in the one for `Barrier<Open>`, and `log` in the generic one. Each transition owns the old barrier, so it can move the log out of it and build a barrier in the other state around it. The doc test goes in `open`'s doc comment: the code the brief describes, after the two `use` lines, run once without `compile_fail` to see the E0599.

<!-- stage: stretch3 -->
The barrier never looks at its `state` value, only at its type. What would let the struct mention `State` without holding one?

---

`std::marker::PhantomData<State>`, whose only value is `PhantomData`. An enum with no variants has no values. A function in a trait with no `self` is called through the type, like the brief's `U::symbol()`, and that works on a type parameter.

---

The `state` field changes type, and every struct literal that fills it, in `new`, `open` and `close`, changes with it. The trait and its two impls go in `gate` beside the states. `sign` goes in the generic `impl` and hands the question on to the state type, as `label` does in the brief. The bound goes on the struct and on every generic `impl`.
