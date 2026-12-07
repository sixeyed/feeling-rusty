<!-- stage: core -->
Every method here is one operation on the queue, apart from the page count. Decide which end of the queue is the front, and stick to it: jobs join at the back and leave from the front.

---

`VecDeque<Job>` is the whole of `PrintQueue`'s data. Its methods come in pairs: `push_back` and `push_front` add, `pop_front` and `pop_back` take away and return an `Option`, so the empty case is already handled for you. `waiting` borrows the queue rather than handing it over, so it returns a reference to the field.

---

Give `PrintQueue` one field, `queue: VecDeque<Job>`, and `new` can be `Self::default()`. `Job::new` builds the struct, turning `document` into an owned `String` with `to_string()`. `submit` is `push_back`, `next_job` is `pop_front`, `jammed` is `push_front`, and `waiting` returns `&self.queue`. For `pages_waiting`, keep a running total and loop over `&self.queue`, adding each job's `pages`.

<!-- stage: stretch1 -->
Two things end the run: the queue running out, and the paper running out. The first fits naturally in the loop's condition. The second you only find out once you've looked at the next job.

---

`while let Some(job) = ...` keeps going for as long as the right-hand side gives `Some`, and `pop_front` gives `None` once the queue is empty. Inside the loop, `break` stops early. You own the job you popped, so you can hand it back to the queue with `push_front` (or your own `jammed`). `paper` is a parameter, so to count it down you need a `mut` copy of it, or `mut paper: u32` in the signature.

---

Make a `Vec<String>` for the names before the loop and return it after. Loop with `while let` over `self.queue.pop_front()`. In the body, first compare `job.pages` with the paper left: if it's more, put the job back at the front and `break`. Otherwise take the pages off the paper and push `job.document` onto the list. Moving `document` out of the job is fine, because the job isn't needed again.

<!-- stage: stretch2 -->
The heap only knows "largest". Everything about which job goes first has to be expressed as one value being larger than another, and the derives do that work for you once the fields are in the right shape.

---

`BinaryHeap` is in `std::collections`, next to `VecDeque`. `push` adds an item, `pop` takes the largest out as an `Option`, and `peek` returns an `Option` of a reference to it. The heap only offers `push` and `pop` when the item type is `Ord`, and a derived `Ord` on a struct needs every field to be `Ord`. The compiler's help lines tell you exactly which derive is missing where.

---

Derive `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord` on `Priority` with the variants in the order `Low`, `Normal`, `Urgent`. Give `Ranked` `Debug, PartialEq, Eq, PartialOrd, Ord`, and add `Eq, PartialOrd, Ord` to `Job`. `PrintRoom` has one field, `jobs: BinaryHeap<Ranked>`, and derives `Debug` and `Default`. `submit` pushes a `Ranked` built from its two arguments. `next_job` pops, and turns `Some(ranked)` into `Some(ranked.job)`; a `match` or `Option::map` will do it.

<!-- stage: stretch3 -->
The room needs to remember something between calls to `submit`: how many jobs it has ever taken. That's not the same as how many are waiting now.

---

A counter field on `PrintRoom` starts at `0` with `Default` and goes up by one on every `submit`. `std::cmp::Reverse(n)` wraps a number so that bigger numbers compare as smaller. And a derived ordering checks fields from top to bottom, stopping at the first one that differs.

---

Add a `u64` field to `PrintRoom` for the next arrival number. In `submit`, build the `Ranked` with `arrival: Reverse(...)` of the counter, push it, then add one to the counter. In `Ranked`, declare `arrival` after `priority` and before `job`: priority has to win first, arrival breaks ties, and the job is never reached because no two arrivals are equal. Add `use std::cmp::Reverse;` at the top.
