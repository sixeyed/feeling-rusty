<!-- stage: core -->
Draw the two boats at the moment the test stops them in `between`. Which gate does each one hold, and which is each one waiting for? Now draw the same moment with the two boats holding the same gate.

---

A deadlock needs a cycle: each thread holds something the next one is waiting for, all the way round. With two mutexes, that cycle can only form if one thread takes them in one order and another thread takes them in the other. It doesn't matter much which order is chosen, only that every passage agrees on it.

---

The fix is in `go_up` and `go_down` in `src/lib.rs`, in the two lines of each that take the gates' mutexes, with `between` still called between them. The comments say how each function picked its first gate; that reasoning is the bug. Each function still holds both guards until the boat has been recorded at both gates.

<!-- stage: stretch1 -->
The sluice's thread needs the chamber's mutex to fill the chamber, and `raise` waits for the sluice. Who holds the chamber's mutex while that waiting goes on?

---

A guard holds its mutex until it's dropped: at the end of its block, at `drop(guard)`, or at the end of the statement for a temporary. Calling out to code you don't control while you hold a guard, whether a closure, a thread you wait for or a channel you receive from, is how a single mutex deadlocks. The starter's comment says why its author held on; look at what `enter` already does to keep other boats out.

---

The fix is in `raise` in `src/stretch1.rs`, and it changes how long guards live, not what's done through them: `enter` and `leave` each need a guard, and no guard may be alive when `sluice` is called. Each of `enter` and `leave` is one step under one guard, so Box office's rule still holds.

<!-- stage: stretch2 -->
Two different things go wrong. A boat that arrives when the water is already at its level never leaves. And a boat that is waiting when the keeper changes the level never hears about it. For each, which line would have to tell it?

---

`wait` sleeps until the condvar is notified, whatever the state is, so it only hears about changes that happen after it starts waiting, and only from code that notifies. `notify_one` wakes one waiting thread and `notify_all` every one; think about how many boats can be waiting for the same level.

---

Two places in `src/stretch2.rs`. `set` needs one more line, after the level has changed. In `wait_for`, the loop waits first and looks afterwards; give it the shape of the bakery customer's loop in the brief, and keep the count of waiting boats right on both sides of it.

<!-- stage: stretch3 -->
Every boat waits at a barrier made for the whole convoy, and still nobody sets off. How many barriers does the starter make, and how many boats wait at each one?

---

A `Barrier` only counts the threads that call `wait` on that barrier. For boats to wait for each other, they all need the same one, as one `Gates` was shared by two boats in core. A `thread::scope` lets every boat's thread borrow something that lives outside the loop; an `Arc` would work too.

---

The fix is in `convoy` in `src/stretch3.rs`: the line that makes the barrier belongs before the threads are started, so there's one for the whole convoy, and each boat's thread needs a way to reach it that doesn't move it out of `convoy`. Nothing else in the thread's closure changes.
