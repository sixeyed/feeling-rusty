Every night, Lantern Street Photo Lab develops the day's scans into prints, and its code does the work the way you learned to in Level 6: a pool of scoped threads, an atomic counter to share the photos out, and a `Mutex` round the totals. It works, and every test of what it does passes. This challenge swaps the hand-built pool for `rayon`, a crate that runs iterators on all your cores, then adds things up without a lock, and finally asks whether any of it was worth it.

A photo here is plain data: a width, a height and a `Vec<u8>` of greyscale pixels, row by row, 0 for black and 255 for white. There are no image files or image crates.

<!-- stage: core -->
`src/lib.rs` has the lab's types and the batch job:

```rust
pub struct Photo { pub order: u32, pub name: String, pub width: usize, pub height: usize, pub pixels: Vec<u8> }
impl Photo {
    pub fn new(order: u32, name: &str, width: usize, height: usize, pixels: Vec<u8>) -> Photo
}
pub struct Print { pub order: u32, pub name: String, pub width: usize, pub height: usize, pub pixels: Vec<u8> }
impl Print {
    pub fn ink(&self) -> u64                       // how much ink the print takes
}

pub fn develop(photo: &Photo) -> Print            // one photo, on the thread that calls it
pub fn develop_all(photos: &[Photo]) -> Vec<Print>  // the whole batch, on a pool of threads
```

`develop` stretches a photo's levels, so its darkest pixel becomes black and its lightest white, then softens it by averaging each pixel with its neighbours. `develop_all` is Log crunch's pool again: as many workers as the machine has cores (`thread::available_parallelism`, from the standard library, says how many), an `AtomicUsize` to hand each worker its next photo, and the prints put back in photo order at the end. `order` is the customer's order number, which stretch 2 uses.

```rust
let photos = vec![Photo::new(1, "strip", 3, 1, vec![50, 100, 150])];
develop_all(&photos)[0].pixels        // [63, 127, 191]
```

Replace the pool with `rayon`. The signature of `develop_all` stays as it is, and so does what it returns: a print for each photo, the same print `develop` makes of it, in the same order as the photos.

First, the crate. `Cargo.toml` has no dependencies yet; add `rayon` the way you added `chrono` in Rota, with `cargo add rayon`. It asks for the newest version, with a line such as `rayon = "1.12.0"`, which cargo reads as that version or any later 1.x. Until your code uses it, cargo warns **warning: unused dependency `rayon`**.

`rayon` gives slices a method `par_iter`, which returns a *parallel iterator*. It has many of `Iterator`'s methods, `map` and `collect` among them, but it shares the items out between the threads of a pool that rayon starts the first time it's needed, with one thread for each logical CPU unless you say otherwise. The methods come from traits, and `use rayon::prelude::*;` brings them all into scope. Here's the shape, on something that isn't a photo:

```rust
use rayon::prelude::*;

fn shout_all(words: &[String]) -> Vec<String> {
    words.par_iter().map(|word| word.to_uppercase()).collect()
}
```

Collecting a `par_iter().map(...)` into a `Vec` gives the results in the order of the slice, whichever thread finished first, as the pool's reports did in Log crunch. The closure you give `map` may run on several threads at once, so it has to be safe to share between them: in Call centre's words, it must be `Send` and `Sync`. A function name such as `develop` is fine on its own.

The tests check what `develop_all` returns, and they passed on the pool too: they can't tell rayon's threads from yours, and they never ask which thread did what or how many there were. So this stage has a check on the source as well: comments aside, `src/lib.rs` must use `par_iter`, and mustn't have `thread::scope`, `thread::spawn` or `Mutex` in it. That's the stage's red light until you're done. The check looks for the word `par_iter`, so `into_par_iter` doesn't count: `develop_all` borrows the photos, and `par_iter` is the short way to borrow them, as `iter` is. It refuses `Mutex` because pushing prints into a locked `Vec` from several threads puts them in the order the threads finish, which a test can only catch when there's more than one core.

On the way you may meet:

- **E0433** "cannot find module or crate `rayon` in this scope", with "use of unresolved module or unlinked crate `rayon`" and the help "if you wanted to use a crate named `rayon`, use `cargo add rayon` to add it to your `Cargo.toml`".
- **E0599** "no method named `par_iter` found for reference `&[Photo]` in the current scope", without the `use` line. Its help, "there is a method `iter` with a similar name", is the sequential code you're replacing: don't take it.

<!-- stage: stretch1 -->
The lab's report needs totals for the whole batch. `src/lib.rs` already has a summary:

```rust
pub struct Summary { pub prints: usize, pub pixels: u64, pub darkest: u8, pub lightest: u8 }
impl Summary {
    pub fn empty() -> Summary                         // the summary of no prints
    pub fn of(print: &Print) -> Summary               // the summary of one print
    pub fn combine(self, other: Summary) -> Summary   // the summary of both together
}
pub fn summarise_all(prints: &[Print]) -> Summary
```

`summarise_all` adds the prints up one at a time in a loop, on one thread. Make it work in parallel, and add one more total:

```rust
pub fn total_ink(prints: &[Print]) -> u64     // the ink every print takes, added up
```

A parallel iterator can't add up the way a loop does, from the first item to the last. rayon splits the items into pieces, works out each piece's answer on whichever thread is free, then combines the pieces' answers, and pieces of pieces, until there's one. It has three ways to do that, shown here on a weather station's rain readings:

```rust
use rayon::prelude::*;

let total: u64 = readings.par_iter().map(|reading| reading.millimetres).sum();

let wettest = readings
    .par_iter()
    .map(|reading| reading.millimetres)
    .reduce(|| 0, |a, b| a.max(b));            // identity, then how to combine two answers

let by_month = readings
    .par_iter()
    .fold(|| [0; 12], |mut months, reading| {    // each piece starts its own accumulator...
        months[reading.month] += reading.millimetres;
        months
    })
    .reduce(|| [0; 12], |mut a, b| {             // ...and the pieces' accumulators are combined
        for month in 0..12 {
            a[month] += b[month];
        }
        a
    });
```

- `sum` adds numbers up, as `Iterator::sum` does.
- `reduce` takes two closures. The first makes the *identity*, a starting value that leaves anything it's combined with unchanged, as 0 does for adding up; rayon calls it as often as it needs one, for any piece. The second combines two answers into one, and rayon calls it on single items, on pieces' answers, and on identities, grouped however it split the work. Unlike `Iterator::reduce`, it doesn't return an `Option`; rayon's `reduce_with` does that.
- `fold` gives each piece an accumulator of its own, made by the first closure, and adds that piece's items to it one at a time with the second. It returns a parallel iterator of accumulators, one for each piece, which `reduce` (or `sum`) then combines. Stretch 2 needs it; here, `reduce` alone may be all you want.

rayon's documentation asks two things of `reduce`: that the combining step be associative, so that combining `a` with `b` and then with `c` gives the same answer as combining `a` with the combination of `b` and `c`, and that the identity be a true identity. How rayon splits the work changes from run to run and machine to machine, so if either is wrong, the answer can be.

`Summary::combine` has only ever been used by `summarise_all`'s loop. Make sure it keeps both promises: the summary of a set of prints comes out the same however their summaries are grouped, and `Summary::empty()` changes nothing it's combined with, on either side. The tests can't make rayon split the work a particular way, so they call `combine` themselves, with the same summaries grouped in different ways, and with `Summary::empty()` on the left and on the right. `summarise_all` of no prints is `Summary::empty()`, and `total_ink` of no prints is 0.

```rust
let a = Summary { prints: 3, pixels: 1200, darkest: 40, lightest: 200 };
let b = Summary { prints: 2, pixels: 300, darkest: 12, lightest: 90 };
a.combine(b)            // Summary { prints: 5, pixels: 1500, darkest: 12, lightest: 200 }
```

This stage checks the source too: comments aside, `src/lib.rs` must use `.sum` and `reduce`, so that the loop doesn't stay as it was. It looks for the word `reduce`, so `reduce_with` doesn't count. It can't tell rayon's `reduce` and `sum` from `Iterator`'s, so it's up to you to start from `par_iter`.

Until `total_ink` exists the tests stop with **E0432** "unresolved import `l7_photo_lab::total_ink`", "no `total_ink` in the root". On the way you may meet:

- **E0277** "expected an `Fn()` closure, found `Summary`", if you give `reduce` a summary rather than a closure that makes one, with the note "wrap the `Summary` in a closure with no arguments: `|| { /* code */ }`". The same goes for `fold`'s first argument.
- **E0061** "this method takes 2 arguments but 1 argument was supplied", with "argument #2 is missing", and **E0593** "function is expected to take 0 arguments, but it takes 2 arguments", if you give `reduce` only the combining step, as `Iterator::reduce` takes it. E0061 has a help line, "you might have meant to call the other method", which points at `Iterator::reduce`: don't take it.

<!-- stage: stretch2 -->
`src/orders.rs` has the lab's billing:

```rust
pub fn ink_by_order(prints: &[Print]) -> HashMap<u32, u64>   // each order's ink, by order number
```

It runs on a pool like the one core replaced, and every worker adds each print's ink to one map behind a `Mutex`. Every worker takes the lock for every print, so the workers spend part of their time waiting for each other. Make it rayon's, with nothing shared: each of rayon's pieces of the batch keeps its own totals, and the pieces' totals are merged at the end. It returns what it returned before: a key for each order with prints in the batch, and no others.

The first thing to try is often to keep one map and drop the lock, writing to it from `for_each`, which is `par_iter`'s way to do something with every item. It doesn't compile:

- **E0596** "cannot borrow `totals` as mutable, as it is a captured variable in a `Fn` closure", with "expects `Fn` instead of `FnMut`".

rayon calls the closure from several threads at the same time, through a shared reference, so it asks for `Fn`: a closure that may not change what it captures. Two threads changing one `HashMap` at once would be a data race, and this is the compiler refusing to let one compile. Wrap the map in a `RefCell` to change it through a shared reference, as you would on one thread, and you get the error Call centre's stretch 2 showed you:

- **E0277** "`RefCell<HashMap<u32, u64>>` cannot be shared between threads safely", with the help "within `{closure@...}`, the trait `Sync` is not implemented for `RefCell<HashMap<u32, u64>>`", the notes "if you want to do aliasing and mutation between multiple threads, use `std::sync::RwLock` instead" and "required because `totals` is used within this closure", and "required by a bound in `rayon::iter::ParallelIterator::for_each`".

`for_each`'s closure must be `Sync`, because every thread works with the same closure, and a closure is `Sync` only if everything it captures is. Don't take the `RwLock` note; a lock is what you're removing. This stage checks that `src/orders.rs` uses `fold` and `reduce`, and has no `Mutex`, `thread::scope` or `thread::spawn` in it, comments aside: the pool goes, as it did in core.

Then the packing list, also in `src/orders.rs`:

```rust
pub fn packing_list(prints: &mut [Print])
```

It puts the prints in order of order number, and an order's prints stay in the order they were in before: they were developed in the order the customer wants them back. `rayon` sorts slices in parallel with methods named after the standard library's, with `par_` in front: `par_sort`, `par_sort_by`, `par_sort_by_key`, and `par_sort_unstable` with its own `_by` and `_by_key`. They take the same arguments as the standard library's, and `use rayon::prelude::*;` brings them in. They don't all treat equal items the same way, and their documentation says which does what. The shape:

```rust
temperatures.par_sort_unstable_by(|a, b| a.total_cmp(b));
```

Use one of rayon's: the check on `src/orders.rs` also refuses the standard library's `.sort_by`, `.sort_by_key`, `.sort_by_cached_key`, `.sort_unstable_by` and `.sort_unstable_by_key`. The tests check the order of every print, including a run of 400 prints for one order.

Until `packing_list` exists the tests stop with **E0432** "unresolved import `l7_photo_lab::orders::packing_list`", "no `packing_list` in `orders`".

<!-- stage: stretch3 -->
Was it worth it? rayon has to share the work out and gather the answers back, and for a small enough batch that costs more than the work. Find out where that is, by measuring, and then make the batch job stay on one thread below that size.

First, a small timing harness, in a new module, `src/timing.rs`, declared in `src/lib.rs` with `pub mod timing;`:

```rust
pub struct Timings { pub durations: Vec<Duration> }   // how long each run took, in the order they ran
impl Timings {
    pub fn median(&self) -> Option<Duration>
}

pub fn time_runs<T>(runs: usize, work: impl FnMut() -> T) -> Timings
```

- `time_runs` calls `work` exactly `runs` times, timing each call on its own, and gives back a duration for each.
- `median` is the middle duration once they're sorted, or halfway between the middle two when there's an even number of them, and `None` when there are none. One slow run, when the machine was busy with something else, moves the median much less than it moves the mean.

Two things from the standard library do the measuring:

```rust
use std::hint::black_box;
use std::time::{Duration, Instant};

let start = Instant::now();
let answer = black_box(brew(black_box(&beans)));
let took: Duration = start.elapsed();
Duration::from_millis(3) + Duration::from_millis(4)    // 7ms; a Duration can be added, and divided by a u32
```

An `Instant` is a moment on a clock that only goes forward, and `elapsed` is the `Duration` since then. `black_box` gives back what you give it, and tells the compiler to assume something might look at it. Without it, the optimiser can notice that the work's answer is never used and leave the work out, and you'd time nothing. The standard library calls it a hint that works on a "best-effort" basis: it's for benchmarks, not something a program's correctness can rely on. This stage checks that `src/timing.rs` uses `Instant` and `black_box`, comments aside.

Then the rule, in `src/lib.rs`:

```rust
pub fn sequential_or_parallel<T>(
    batch: usize,
    parallel_from: usize,
    sequential: impl FnOnce() -> T,
    parallel: impl FnOnce() -> T,
) -> T

pub fn develop_batch(photos: &[Photo], parallel_from: usize) -> Vec<Print>
```

- `sequential_or_parallel` calls `sequential` when `batch` is less than `parallel_from`, and `parallel` when it's that or more, and returns what it returns. Only one of them runs.
- `develop_batch` develops the photos on the calling thread with `develop` when there are fewer than `parallel_from` of them, and with `develop_all` otherwise, choosing with `sequential_or_parallel`. The prints are the same either way, in the same order. No test can see which way `develop_batch` went, so a second check looks for a call to `sequential_or_parallel(` in `src/lib.rs`, comments aside.

The tests never time anything, because a timing test passes or fails with whatever else the machine is doing. They count how many times `time_runs` calls its work, give `Timings` durations they made up, and give `sequential_or_parallel` two closures that note whether they ran.

Now measure. Write a program in `examples/measure.rs`: a file in `examples` is a small program of its own that can use your crate as `l7_photo_lab`, and `cargo run --release --example measure` runs it. `--release` matters: without it the code isn't optimised, and you'd be timing something no one runs. Time batches of different sizes both ways, `develop` in a loop and `develop_all`, for small thumbnails of 8 by 8 pixels and for full scans of 640 by 480, and print the medians. Where does parallel start to win for each? Would you choose one `parallel_from` for both? Nothing checks the program; it's there to answer the question.

Until the timing module exists the tests stop with **E0432** "unresolved import `l7_photo_lab::timing`", "could not find `timing` in `l7_photo_lab`", and **E0432** "unresolved imports `l7_photo_lab::develop_batch`, `l7_photo_lab::sequential_or_parallel`". On the way you may meet **E0594** "cannot assign to `calls`, as it is a captured variable in a `Fn` closure", in the tests, if `time_runs` takes `impl Fn` instead of `impl FnMut`: the test's work counts its calls in a variable it captures.
