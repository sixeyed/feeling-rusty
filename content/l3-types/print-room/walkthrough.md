<!-- stage: core -->
A print queue is used at both ends: new jobs join at the back, the printer takes from the front, and a jammed job goes back in at the front. A `Vec` is only quick at one end. `vec.remove(0)` works, but it moves every remaining item down one place to close the gap, and `vec.insert(0, job)` moves them all up, so both get slower as the queue grows. `VecDeque` stores its items in a ring: it keeps track of where the front is, so adding or removing at either end doesn't move anything else (apart from the occasional regrow when it fills up, just like a `Vec`).

```rust
use std::collections::VecDeque;

impl Job {
    pub fn new(document: &str, pages: u32) -> Job {
        Job {
            document: document.to_string(),
            pages,
        }
    }
}

#[derive(Debug, Default)]
pub struct PrintQueue {
    queue: VecDeque<Job>,
}

impl PrintQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn submit(&mut self, job: Job) {
        self.queue.push_back(job);
    }

    pub fn next_job(&mut self) -> Option<Job> {
        self.queue.pop_front()
    }

    pub fn jammed(&mut self, job: Job) {
        self.queue.push_front(job);
    }

    pub fn waiting(&self) -> &VecDeque<Job> {
        &self.queue
    }

    pub fn pages_waiting(&self) -> u32 {
        let mut total = 0;
        for job in &self.queue {
            total += job.pages;
        }
        total
    }
}
```

Most of the methods are a single call, and that's the point: once the data is in the right collection, the queue's rules are the collection's own operations. `pop_front` already returns an `Option<Job>`, `None` when the queue is empty, so `next_job` has nothing to check.

`waiting` returns `&VecDeque<Job>`, a shared borrow of the field. Callers can look at the front, the back and the length, and loop over it, but they can't change the queue behind the print room's back. The field itself stays private.

Which end is "front" is a choice, not a rule. `push_front` with `pop_back` would also be a queue. What matters is that every method agrees, and `front()` on the result of `waiting` is the next job only because `submit` uses `push_back`.

As an aside, with iterator adapters (level 4) `pages_waiting` is one line: `self.queue.iter().map(|job| job.pages).sum()`.

<!-- stage: stretch1 -->
"Keep taking from the front until there's nothing left" is exactly what `while let` says. Each time round, the loop calls `pop_front` and tries to match the result against `Some(job)`. A match runs the body with `job` bound; `None` ends the loop.

```rust
impl PrintQueue {
    pub fn run(&mut self, paper: u32) -> Vec<String> {
        let mut paper = paper;
        let mut printed = Vec::new();
        while let Some(job) = self.queue.pop_front() {
            if job.pages > paper {
                self.queue.push_front(job);
                break;
            }
            paper -= job.pages;
            printed.push(job.document);
        }
        printed
    }
}
```

The second way out is the paper. You only know whether the next job fits once you have it, so the check is inside the loop, and a job that doesn't fit goes straight back where it came from with `push_front` before `break` leaves the loop. That's the same move as `jammed`, and you could call `self.jammed(job)` instead. Because `VecDeque` is quick at the front, popping and pushing back costs next to nothing.

`printed.push(job.document)` moves the `String` out of the job. Nothing needs the job afterwards, so there's no need to clone.

`paper -= job.pages` can't underflow: it only runs when `job.pages <= paper`.

`while let` is shorthand. Written out, it's a `loop` with a `match` that breaks on `None`:

```rust
loop {
    match self.queue.pop_front() {
        Some(job) => { /* ... */ }
        None => break,
    }
}
```

That's why this stage runs clippy: it spots that shape and suggests `while let` (the `while_let_loop` lint).

Another approach is to look before taking: `while let Some(job) = self.queue.front()` borrows the front job, so you can check its pages without removing it. Then you need a second call to `pop_front` to take it, and an `unwrap` on a result you already know is `Some`. Popping first and putting back is simpler here.

<!-- stage: stretch2 -->
A `BinaryHeap` keeps its items arranged so the largest is always on top. `pop` takes time proportional to the logarithm of the heap's size, `push` takes no longer than that and usually less, and `peek` is instant. It never sorts the whole collection, which is why `iter()` on a heap visits items in no useful order; only `peek`, `pop` and `into_sorted_vec` are ordered.

```rust
use std::collections::BinaryHeap;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Job {
    pub document: String,
    pub pages: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Normal,
    Urgent,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ranked {
    pub priority: Priority,
    pub job: Job,
}

#[derive(Debug, Default)]
pub struct PrintRoom {
    jobs: BinaryHeap<Ranked>,
}

impl PrintRoom {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn submit(&mut self, job: Job, priority: Priority) {
        self.jobs.push(Ranked { priority, job });
    }

    pub fn next_job(&mut self) -> Option<Job> {
        self.jobs.pop().map(|ranked| ranked.job)
    }

    pub fn waiting(&self) -> &BinaryHeap<Ranked> {
        &self.jobs
    }
}
```

"Largest" means whatever the item type's `Ord` says, so the design work is all in the derives. A derived ordering on an enum follows the order the variants are declared: `Low` is less than `Normal`, which is less than `Urgent`. Reorder the variants and you change the ranking without touching any other code.

On a struct, the derived ordering compares the fields in the order they're declared, like words in a dictionary: the first field decides, and the next field is only looked at when the ones before it are equal. `Ranked` declares `priority` first, so priority wins. That's also why `Job` had to become `Ord`: when two priorities are equal, the comparison carries on into `job`, and the derive won't compile unless it can. If you'd declared `job` first, jobs would be ranked by document name, then page count, and priority would only matter between two identical jobs.

`next_job` uses `Option::map` to unwrap the `Ranked` and keep only its job. A `match` with `Some(ranked) => Some(ranked.job)` and `None => None` means the same thing.

Writing `Ord` by hand is also possible, with an `impl Ord for Ranked` block. That's a trait implementation, which is level 4; deriving and choosing the field order covers this case.

<!-- stage: stretch3 -->
Equal priorities fell through to comparing jobs, so a tie went to whichever document name sorts last. To print equals in arrival order, there has to be a field between `priority` and `job` that records arrival, and it has to make *earlier* jobs *larger*.

```rust
use std::cmp::Reverse;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ranked {
    pub priority: Priority,
    pub arrival: Reverse<u64>,
    pub job: Job,
}

#[derive(Debug, Default)]
pub struct PrintRoom {
    jobs: BinaryHeap<Ranked>,
    arrivals: u64,
}

impl PrintRoom {
    pub fn submit(&mut self, job: Job, priority: Priority) {
        self.jobs.push(Ranked {
            priority,
            arrival: Reverse(self.arrivals),
            job,
        });
        self.arrivals += 1;
    }
}
```

`Reverse` is a one-field tuple struct whose ordering is the opposite of its contents: `Reverse(1) > Reverse(2)`. Wrapping the arrival number in it turns "lowest number first" into "largest first", which is what the heap gives you. It's also the standard way to get a smallest-first heap: `BinaryHeap<Reverse<u32>>` pops the smallest number.

The field order now reads as the rule: priority decides; if that's equal, arrival decides. Two waiting jobs never share an arrival number, so the comparison never reaches `job` any more, but `Job` still has to be `Ord` for the derive to compile.

The counter has to be a field of its own. Using `self.jobs.len()` as the arrival number looks right until a job prints: the heap shrinks, the next job gets a number that's already in use, and the tie goes back to comparing document names. A `u64` won't run out: at a million jobs a second it would last over half a million years.

A common slip is putting `arrival` first. Then the earliest job always prints next, whatever its priority, and the room is back to being a plain queue.
