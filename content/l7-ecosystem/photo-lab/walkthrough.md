<!-- stage: core -->
Thirty-odd lines of pool become one expression.

```rust
// Cargo.toml
[dependencies]
rayon = "1.12.0"      # what cargo add wrote; "1" asks for any 1.x just the same
```

```rust
// src/lib.rs
use rayon::prelude::*;

/// Develops every photo in the batch, in parallel.
///
/// The prints come back in the same order as the photos.
pub fn develop_all(photos: &[Photo]) -> Vec<Print> {
    photos.par_iter().map(develop).collect()
}
```

The `use` lines for `AtomicUsize`, `Ordering` and `thread` go too, and the compiler's unused-import warnings say so.

Everything the pool did by hand, rayon does for you. It keeps a pool of threads for the whole program, the *global* pool, started the first time a parallel iterator needs it. How many threads it has is rayon's choice: at present, its docs say, one for each logical CPU, unless the `RAYON_NUM_THREADS` environment variable says otherwise, and not one per photo. Instead of handing out one photo at a time from a counter, rayon splits the slice in halves, and halves again, and an idle thread *steals* a half that a busy thread hasn't started yet.

Order is the part to be sure of, because the pool took care over it. rayon's README promises that parallel iterators give the same results as their sequential versions, apart from side effects such as printing, and `collect`'s own example checks a parallel collect against a sequential one. Collecting into a `Vec` puts each result where its item was, whichever thread finished first, so the `Option` slots and the final `expect` have nothing left to do.

The mistake the old code's shape invites is `par_iter().for_each(...)` pushing prints into a `Mutex<Vec<Print>>`. The prints arrive in the order threads finish, and every thread queues for the lock. On several cores the test with 120 photos, biggest first, would usually catch the order; on one core it never would, so the stage's check refuses `Mutex` in `src/lib.rs` instead. The order comes from `collect`, and nothing else is needed.

`photos.par_iter()` lends out `&Photo`s, as `iter()` does. `into_par_iter()` takes ownership, and `par_iter_mut()` lends `&mut` items, which rayon can share out safely because no two threads ever get the same item.

<!-- stage: stretch1 -->
One field in `combine`, and the loop becomes a `reduce`.

```rust
impl Summary {
    /// The summary of the prints in `self` and in `other` together.
    pub fn combine(self, other: Summary) -> Summary {
        Summary {
            prints: self.prints + other.prints,
            pixels: self.pixels + other.pixels,
            darkest: self.darkest.min(other.darkest),
            lightest: self.lightest.max(other.lightest),
        }
    }
}

/// Summarises a batch of prints, in parallel.
pub fn summarise_all(prints: &[Print]) -> Summary {
    prints
        .par_iter()
        .map(Summary::of)
        .reduce(Summary::empty, Summary::combine)
}

/// How much ink the whole batch takes, adding up in parallel.
pub fn total_ink(prints: &[Print]) -> u64 {
    prints.par_iter().map(Print::ink).sum()
}
```

The starter's `prints: self.prints + 1` was right for the only way the loop used it: a running total on the left, one print on the right. `reduce` calls `combine` with a piece's answer on each side, so with the bug, two pieces of fifty prints came to fifty-one. It isn't associative either: three single prints grouped one way make 3, the other way 2. Worse, the answer depends on how rayon split the work, which changes with the machine and with how busy it is. That's why the tests call `combine` directly with every grouping, rather than hoping rayon will split the batch a particular way.

`Summary::empty` is passed by name, and is a function that makes the identity each time it's called: rayon starts every piece from one, and may call it many times. It must change nothing it's combined with, which is why `darkest` starts at 255, not 0.

rayon's docs ask for an associative `op` and a true identity, and say nothing about commutative. Their own example joins letters with `reduce` and expects `"abcde"`, which only works because the left piece stays on the left. Our `combine` happens to be commutative as well.

`map` then `reduce` makes one `Summary` for each print, which costs nothing much for a small `Copy` struct. `fold` builds each piece's answer in one accumulator, and is the better choice when the accumulator is expensive to make, as stretch 2's is. `sum` is `reduce` with 0 and `+`; rayon's docs warn that for floating-point numbers, whose `+` isn't quite associative, the last digits can change from run to run.

<!-- stage: stretch2 -->
Each piece of the batch gets a map of its own, and the maps meet at the end.

```rust
// src/orders.rs
use crate::Print;
use rayon::prelude::*;
use std::collections::HashMap;

/// How much ink each order's prints took, by order number.
pub fn ink_by_order(prints: &[Print]) -> HashMap<u32, u64> {
    prints
        .par_iter()
        .fold(HashMap::new, |mut totals, print| {
            *totals.entry(print.order).or_insert(0) += print.ink();
            totals
        })
        .reduce(HashMap::new, merge)
}

/// Adds the totals in `other` to those in `totals`.
fn merge(mut totals: HashMap<u32, u64>, other: HashMap<u32, u64>) -> HashMap<u32, u64> {
    for (order, ink) in other {
        *totals.entry(order).or_insert(0) += ink;
    }
    totals
}

/// Puts the prints in packing order: by order number, and within an order,
/// in the order they were in before.
pub fn packing_list(prints: &mut [Print]) {
    prints.par_sort_by_key(|print| print.order);
}
```

`for_each`, `map`, `fold` and `reduce` all ask for closures that are `Fn + Sync + Send`. `Fn` because rayon calls one closure from several threads at once, through a shared reference, so it can't change what it captures; that's E0596. `Sync` because sharing the closure shares everything it captures, so a captured `RefCell` or `Cell` is refused, as in Call centre, and so is an `Rc`. The starter compiled for a different reason. Its closures went to `thread::scope`'s `spawn`, which asks for `FnOnce + Send`, and each captured a `&Mutex<HashMap<...>>`, which is `Send` because `Mutex` is `Sync`: the lock makes shared changes safe by making the threads take turns.

`fold`'s accumulator belongs to one piece on one thread, and its closure *returns* the map, so changing it needs no lock. rayon's docs say to expect a number of accumulators roughly in proportion to the number of CPUs, not one per print, which is why `fold` suits a `HashMap`: `map` then `reduce` would build a map for every print. `merge` is associative, and an empty map is its identity, so `reduce` can join the maps in any grouping.

`par_sort_by_key` is stable: rayon's docs say it "does not reorder equal elements". `par_sort_unstable_by_key` "might not preserve the order of equal elements", and in exchange it sorts in place without allocating, and is usually faster. Stable is the one the packing list needs. Unstable sorts often leave a few equal items in order by luck, which is why one test has a run of 400.

<!-- stage: stretch3 -->
The harness is a loop and a sort; the rule is one comparison.

```rust
// src/timing.rs
use std::hint::black_box;
use std::time::{Duration, Instant};

impl Timings {
    pub fn median(&self) -> Option<Duration> {
        let mut sorted = self.durations.clone();
        sorted.sort();
        let middle = sorted.len() / 2;
        match sorted.len() {
            0 => None,
            len if len % 2 == 1 => Some(sorted[middle]),
            _ => Some((sorted[middle - 1] + sorted[middle]) / 2),
        }
    }
}

pub fn time_runs<T>(runs: usize, mut work: impl FnMut() -> T) -> Timings {
    let mut durations = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        black_box(work());
        durations.push(start.elapsed());
    }
    Timings { durations }
}
```

```rust
// src/lib.rs
pub fn sequential_or_parallel<T>(
    batch: usize,
    parallel_from: usize,
    sequential: impl FnOnce() -> T,
    parallel: impl FnOnce() -> T,
) -> T {
    if batch < parallel_from {
        sequential()
    } else {
        parallel()
    }
}

pub fn develop_batch(photos: &[Photo], parallel_from: usize) -> Vec<Print> {
    sequential_or_parallel(
        photos.len(),
        parallel_from,
        || photos.iter().map(develop).collect(),
        || develop_all(photos),
    )
}
```

On one ten-core laptop, a release build gave numbers of this shape. A full scan takes about 4ms, so two scans in parallel already take half the time. A thumbnail takes about a microsecond, and handing a few to the pool cost tens of microseconds: one thread was faster up to 64 thumbnails, and parallel won by 256. Your numbers will differ, which is the point of measuring on the machine that runs the code, and one `parallel_from` can't suit both, which is why the caller passes it in. The size that matters is really the amount of work, not the count of photos.

`black_box(work())` keeps the work: the standard library promises only a "best-effort" hint, and says it can "generally be relied upon for benchmarking". The median shrugs off a run that met a busy machine, which a mean doesn't.

For real benchmarks, `criterion` adds warm-up runs, a hundred samples by default, statistics, and a comparison with the last run. In `Cargo.toml`, `criterion = "0.8"` under `[dev-dependencies]`, and a `[[bench]]` with `name = "develop"` and `harness = false`; then `benches/develop.rs`, run with `cargo bench`:

```rust
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use l7_photo_lab::{develop, develop_all, Photo, Print};
use std::hint::black_box;

fn develop_thumbnails(c: &mut Criterion) {
    let mut group = c.benchmark_group("thumbnails");
    for size in [16, 64, 256] {
        let photos = thumbnails(size);    // a helper that makes `size` 8 by 8 photos
        group.bench_with_input(BenchmarkId::new("one thread", size), &photos, |b, photos| {
            b.iter(|| black_box(photos).iter().map(develop).collect::<Vec<Print>>())
        });
        group.bench_with_input(BenchmarkId::new("parallel", size), &photos, |b, photos| {
            b.iter(|| develop_all(black_box(photos)))
        });
    }
    group.finish();
}

criterion_group!(benches, develop_thumbnails);
criterion_main!(benches);
```

`criterion::black_box` is deprecated in favour of `std::hint::black_box`. Its first build took about six times as long as this crate's here, which is why the challenge leaves it out.
