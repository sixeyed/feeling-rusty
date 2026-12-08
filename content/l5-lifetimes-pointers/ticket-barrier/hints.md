<!-- stage: core -->
Every method gives away something the barrier must go on having: a slot, a screen, a log. For each one, ask what should be left behind when the value comes out: nothing, a particular value, an empty one, or the other barrier's.

---

`mem::take` leaves the type's default behind, `mem::replace` leaves the value you hand it, and `mem::swap` leaves the other place's value. For an `Option`, its own `take` and `replace` methods do the first two, and are what most Rust code uses on one.

---

In `insert`, read the ticket's number for the log before the ticket goes into the slot, because after that it's been moved. In `return_ticket`, take from the slot before you log anything. `show`, `collect_log` and `swap_logs` each need one call on the field, with the tool whose leftover is what the brief says the barrier keeps.

<!-- stage: stretch1 -->
The barrier has to close on every way out of a block: the end, an early `return`, an explicit drop. Don't look for something to put on each path; look for the one thing that happens on all of them.

---

`impl Drop for` a type runs its `drop(&mut self)` whenever a value of that type is dropped. A guard that keeps a `&mut Barrier` can reach the barrier's log from inside `drop`. A struct with a reference in it needs a lifetime parameter, as Timetable's `Departure<'a>` did.

---

Four places to write code: `open`, `hold` in `impl Passage<'_>`, and one `Drop` impl per guard. In `hold`, the guard must borrow from the passage, so look at what the compiler says about moving out of `self.barrier`.

<!-- stage: stretch2 -->
Treat each state as a type of its own, and decide which of them each method belongs to. A method that only exists in one state can only be called in that state.

---

A type per state, and methods that exist for only one of them: in Hire shop, an `impl` block's bound decided which fleets had a method. A doc test that must not compile is a ```` ```compile_fail ```` block in a `///` comment.

---

`open` goes in an `impl` block for `Barrier<Closed>` alone and `close` in one for `Barrier<Open>`, each written with the state's name where a generic `impl` has its parameter; `log` goes in an `impl<State>` block that covers every state. The transitions own the old barrier, so what's inside it can be reused in the new one. The doc test goes on `open`; write it without `compile_fail` first and read the error.

<!-- stage: stretch3 -->
The barrier never looks at its `state` value, only at its type. And once the states have no values, there's nothing to put in that field. What would let the struct mention `State` without holding one?

---

`std::marker::PhantomData<State>`, whose only value is `PhantomData`. An enum with no variants has no values, and takes no space.

---

Two places change: the two state declarations, and the `Barrier` struct's `state` field, along with every struct literal that fills that field in `new`, `open` and `close`. Nothing else in `gate` needs to change.
