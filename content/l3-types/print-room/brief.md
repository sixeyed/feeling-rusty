An office has one printer and a lot of people who need things printed. Every document sent to it becomes a job, and jobs wait their turn. You're writing the library that keeps the queue: first a plain first-come, first-served line, then a print room where urgent jobs get to jump ahead.

<!-- stage: core -->
The starter has a finished `Job` struct, with a `document` name and a number of `pages`, and an empty `PrintQueue`. Give `PrintQueue` its field and fill in the methods:

```rust
impl Job {
    pub fn new(document: &str, pages: u32) -> Job
}

impl PrintQueue {
    pub fn new() -> Self
    pub fn submit(&mut self, job: Job)            // join the back of the queue
    pub fn next_job(&mut self) -> Option<Job>     // take the job at the front
    pub fn jammed(&mut self, job: Job)            // put a job back at the front
    pub fn waiting(&self) -> &VecDeque<Job>       // the waiting jobs, front first
    pub fn pages_waiting(&self) -> u32            // pages across all waiting jobs
}
```

A queue takes from one end and adds at the other. A `Vec` is quick to add to and remove from at the back, but taking the first item means shuffling every other item along one place. `std::collections::VecDeque` (say "vec deck", a *double-ended queue*) is quick at both ends. It has the `Vec` methods you know, such as `len`, `is_empty` and `for job in &queue`, plus `push_back`, `pop_front`, `push_front`, `pop_back`, `front` and `back`. The starter already imports it, and `waiting` returns one.

- `next_job` is `None` when nothing is waiting.
- When a job jams, the printer hands it back and it goes to the *front* of the queue, ahead of everything else, to be printed next.

```rust
let mut queue = PrintQueue::new();
queue.submit(Job::new("Minutes", 3));
queue.submit(Job::new("Agenda", 1));
queue.pages_waiting();           // 4
queue.waiting().back();          // Some(&Job { document: "Agenda".to_string(), pages: 1 })
let job = queue.next_job();      // Some(the Minutes job)
queue.jammed(job.unwrap());      // the Minutes are first in line again
```

<!-- stage: stretch1 -->
Now print. Add a method that works through the queue from the front:

```rust
impl PrintQueue {
    pub fn run(&mut self, paper: u32) -> Vec<String>
}
```

`paper` is the number of sheets in the tray, and each page uses one sheet. `run` prints the job at the front, takes its pages off the paper, and moves on to the next, until the queue is empty or the job at the front needs more sheets than are left. That job stays at the front of the queue, and so does everything behind it: a short job further back doesn't get to skip ahead. `run` returns the names of the documents it printed, in the order it printed them.

You've used `if let` to run some code once when a pattern matches. `while let` is its loop: it checks the pattern before each pass, runs the body while it matches, and stops the first time it doesn't.

```rust
let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    println!("{top}");   // 3, then 2, then 1; the loop ends when pop gives None
}
```

That's the shape for this method: keep taking jobs off the front for as long as there are any. Taking a job off doesn't commit you to printing it; the core stage gave you a way to put one back.

```rust
// Minutes (3 pages), Agenda (1), Annual report (40), Rota (2)
queue.run(20);    // vec!["Minutes", "Agenda"]: the report needs 40 sheets and only 16 are left
queue.waiting();  // Annual report, then Rota
```

This stage is also checked with clippy: `cargo clippy --all-targets -- -D warnings` must be clean. It also checks that `src/lib.rs` uses `while let`.

<!-- stage: stretch2 -->
Some jobs can't wait. The print room keeps a separate queue where the most urgent job always prints next. Add these types and methods:

```rust
pub enum Priority {
    Low,
    Normal,
    Urgent,
}

pub struct Ranked {
    pub priority: Priority,
    pub job: Job,
}

pub struct PrintRoom { /* your field */ }

impl PrintRoom {
    pub fn new() -> Self
    pub fn submit(&mut self, job: Job, priority: Priority)
    pub fn next_job(&mut self) -> Option<Job>
    pub fn waiting(&self) -> &BinaryHeap<Ranked>
}
```

`std::collections::BinaryHeap` is a collection whose `pop` always takes out the *largest* item, and whose `peek` shows you that item without removing it. Push the jobs in any order and they come out largest first. So the trick is to make the most urgent job the largest one. That's what `Ranked` is for: it pairs a job with its priority, so the heap has something to compare.

The heap has to know how to compare its items, and for that it needs the derives `PartialEq`, `Eq`, `PartialOrd` and `Ord`. You've met `PartialEq` and `PartialOrd`, and in the door list you derived `Ord` on `Table` so a `BTreeMap` could sort it; here is what that promises. `Eq` and `Ord` are their stricter versions: they promise that every value equals itself and that any two values can be put in order. A `u32` keeps those promises; an `f64` doesn't, because `NaN` isn't equal to anything, itself included. `Ord` needs the other three as well, so you derive all four together.

- Derive `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd` and `Ord` on `Priority`. A derived ordering on an enum follows the order the variants are written in, so `Low < Normal < Urgent`.
- Give `PrintRoom` a `BinaryHeap<Ranked>` field and derive `Debug` and `Default` on it, as on `PrintQueue`. Give `Ranked` only `Debug` to begin with. Write `submit` and `next_job`, build, and read the error: the heap's `push` and `pop` aren't available because `Ranked` isn't `Ord`. The help line lists the four derives to add.
- Add them and build again. Now it's `Job` that's missing `Eq` and `Ord`. A derived comparison of two `Ranked` values compares their fields, so every field has to be comparable too. Add `Eq`, `PartialOrd` and `Ord` to `Job`'s derive line. `Job` derives them field by field as well, so two jobs compare by document name first and page count second.

Jobs with the same priority come out in some order the tests don't check yet. The next stage fixes that.

```rust
room.submit(Job::new("Newsletter", 8), Priority::Low);
room.submit(Job::new("Minutes", 3), Priority::Normal);
room.submit(Job::new("Boarding passes", 2), Priority::Urgent);
room.waiting().peek();   // Some(&Ranked { priority: Priority::Urgent, job: the boarding passes })
room.next_job();         // Some(the boarding passes), then the minutes, then the newsletter
```

<!-- stage: stretch3 -->
Submit a few `Normal` jobs and see what order they come out in. It usually isn't the order they went in. When two `Ranked` values have the same priority, the derived comparison moves on to the next field, the `Job`, and compares the document names. The heap pops the largest, so among equals the name that sorts last prints first. Make jobs of equal priority print in the order they arrived.

Give each job an arrival number when it's submitted: `0` for the first job the room ever takes, then `1`, `2` and so on. Numbers are never reused, even after a job has printed. Store it in a new public field on `Ranked`:

```rust
pub arrival: Reverse<u64>,
```

Lower numbers arrived earlier and must rank higher, but the heap pops the largest. `std::cmp::Reverse` is a wrapper that flips a comparison: `Reverse(1) > Reverse(2)` is `true`. Its field is public, so you build one with `Reverse(n)`, and it is `Ord` whenever the value inside is, so a `Reverse<u64>` field doesn't stop `Ranked` deriving `Ord`.

A derived ordering compares fields in the order they're declared, from top to bottom, and only looks at a field when every field above it is equal. So it matters where you put `arrival`.

```rust
room.submit(Job::new("Minutes", 3), Priority::Normal);
room.submit(Job::new("Agenda", 1), Priority::Normal);
room.submit(Job::new("Contract", 9), Priority::Urgent);
room.waiting().peek().unwrap().arrival;   // Reverse(2): the urgent contract still goes first
room.next_job();                          // the contract, then the minutes, then the agenda
```
