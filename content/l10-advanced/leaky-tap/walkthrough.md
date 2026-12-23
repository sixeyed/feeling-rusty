<!-- stage: core -->
The starter read first and checked second, so for hour 24 the read went four bytes past the end of the vector's 96. The test still passed, because the value was thrown away and those bytes happened to be readable. The fix doesn't need `unsafe` at all:

```rust
pub fn litres(&self, hour: usize) -> Option<u32> {
    self.litres.get(hour).copied()
}
```

`get` checks the index before it reads, and gives `None` rather than reading for an hour past the end. `copied` turns the `Option<&u32>` into an `Option<u32>`.

Why wasn't the check after the read enough? The Reference says a program must never have UB, and `unsafe` "only means that avoiding undefined behavior is on the programmer"; the Rustonomicon puts it more bluntly, that UB "gives the compiler full rights to do arbitrarily bad things to your program". Optimisers use that. Having seen the read, the compiler is entitled to conclude `hour` was in bounds, because any other value would be UB, and from there that the `if` is always true. Nothing obliges it to, but the code you wrote no longer describes what runs.

You can see std make the same deduction on purpose. With `self.litres.get_unchecked(hour)` in place of the pointer, a debug build stops at once with "unsafe precondition(s) violated: slice::get_unchecked requires that the index is within the slice", followed by "This Undefined Behavior check is optional, and cannot be relied on for safety." That check is only in debug builds. In a release build on our Mac (`cargo test --release --test core`), the same test failed with `left: Some(7)` and `right: None`, and `Some(5)` the next time: `get_unchecked` tells the optimiser outright that the index is in bounds, so the `if` was gone and the garbage came back. The raw-pointer version passed in both builds, which proves only that this compiler didn't make the deduction this time.

So the stage's check is a `source` check: a test only shows what the program did this time. Miri finds most UB on the paths the tests take, without proving there is none, and safe code can't have UB at all.

<!-- stage: stretch1 -->
The starter called `assume_init` on line one, before a single slot was written. That is the moment the UB happens: the `MaybeUninit` docs say calling it "when the content is not yet fully initialized causes immediate undefined behavior", and that it's a common mistake to think integers are exempt. Uninitialised memory isn't some fixed but unknown bit pattern: reading it twice can give two answers, so the compiler isn't obliged to treat it as any value at all. The fix keeps the array as a `MaybeUninit` until the last line:

```rust
pub fn fill<T, const N: usize>(items: impl IntoIterator<Item = T>) -> Option<[T; N]> {
    let mut items = items.into_iter();
    let mut array = MaybeUninit::<[T; N]>::uninit();
    let first = array.as_mut_ptr().cast::<T>();
    for filled in 0..N {
        let Some(item) = items.next() else {
            // SAFETY: slots `0..filled` were written on earlier rounds and
            // nothing else owns them, so this is the one time they're dropped.
            // The slots after them were never written, and aren't touched.
            unsafe { ptr::drop_in_place(ptr::slice_from_raw_parts_mut(first, filled)) };
            return None;
        };
        // SAFETY: `filled < N`, so the slot is inside the array, and it hasn't
        // been written yet, so nothing is overwritten without being dropped.
        unsafe { first.add(filled).write(item) };
    }
    // SAFETY: the loop wrote every one of the `N` slots.
    Some(unsafe { array.assume_init() })
}
```

The leak was the starter's attempt at the other half. It knew dropping a half-filled `[T; N]` would drop garbage, so it forgot the whole array, including the items it had taken. A `MaybeUninit` drops nothing by itself, which is safe but means the cleanup is yours. `filled` is exactly what that cleanup needs to know, and `drop_in_place` on the slice of written slots drops each one once.

The array-of-`MaybeUninit` shape works too: `[const { MaybeUninit::uninit() }; N]`, `write` into each slot, `assume_init_drop` on the filled ones, then a pointer cast to `[T; N]`. The std docs use `mem::transmute` for that last step, which works for an array whose length is a number, but not for a generic `N`.

One leak remains, and it's allowed. If `items.next()` panics part way, the written slots are never dropped. Leaking is safe in Rust, and the `MaybeUninit` docs say the same about their own example.

<!-- stage: stretch2 -->
A data race is UB, and the starter's `# Safety` sections put the job of avoiding one on every caller, which the app, with its thread per meter, could never do. The fix moves the synchronisation into the types, so that there's nothing left to promise:

```rust
static TOTAL_LITRES: AtomicU64 = AtomicU64::new(0);
static TARIFF: OnceLock<Tariff> = OnceLock::new();

pub fn record(litres: u64) {
    TOTAL_LITRES.fetch_add(litres, Ordering::Relaxed);
}

pub fn total() -> u64 {
    TOTAL_LITRES.load(Ordering::Relaxed)
}

pub fn tariff() -> &'static Tariff {
    TARIFF.get_or_init(Tariff::load)
}
```

`fetch_add` is one indivisible read and write, so eight threads adding at once lose nothing. `get_or_init` runs `Tariff::load` once, however many threads arrive together; the rest wait and get the same reference.

Why did the 2024 edition make `&TARIFF` and `&mut TARIFF` errors? The edition guide says merely taking such a reference against the rule that a value is either shared or mutable "has always been instantaneous undefined behavior, even if the reference is never read from or written to", and that keeping to that rule for a `static mut` means reasoning about the whole program at once. `&raw mut` was the escape hatch it describes for when no safe type will do, with the warning that "you still need to uphold the aliasing constraints". The starter used it to hide the reference, not avoid it: `get_or_insert_with` still took a `&mut`. Even on one thread, a second call made a fresh `&mut` while the first caller's `&'static Tariff` was alive. Miri's default rules, Stacked Borrows, report that too ("was later invalidated ... by a Unique function-entry retag"), though its alternative Tree Borrows model, turned on with `-Zmiri-tree-borrows`, doesn't. The 2024 edition rejects the reference because getting it right is that hard.

The guide's advice is the fix here: an immutable `static` of a type with interior mutability. A `Mutex<u64>` would also be correct, just heavier than a counter needs.

<!-- stage: stretch3 -->
Neither bug changed a value, which is why no test saw them, and both are gone once the raw pointers are:

```rust
pub fn last_above(&self, litres: u32) -> Option<usize> {
    self.litres.iter().rposition(|&reading| reading > litres)
}

pub fn swap(&mut self, a: usize, b: usize) {
    let len = self.litres.len();
    assert!(
        a < len && b < len,
        "can't swap {a} and {b} in a history of {len} readings"
    );
    self.litres.swap(a, b);
}
```

The first report was about arithmetic, not a read. The std docs for `sub` say that if the offset isn't zero, "the entire memory range between self and the result" must be in bounds of the allocation, so a pointer may end up one past the end, but never one before the start. The starter stepped back before checking whether it was at the first reading, so every search that found nothing made that pointer, and never used it. If you want a pointer that may wander, `wrapping_sub` is allowed to; only using it out of bounds is UB.

The second was aliasing. The Reference's outline of the rules says a `&mut T` must point to memory that no other reference points to while it's live. `swap(1, 1)` made two `&mut` to the same reading. Under Stacked Borrows, making the second took the first's permission away ("later invalidated ... by a Unique retag"), and putting the first into the tuple used it, before `mem::swap` ever ran. Tree Borrows reports the same code differently, at a write inside `mem::swap`, but reports it. `slice::swap` uses `ptr::swap`, which is written to allow the two places to be the same.

Each is fixable with pointers too: step back only after checking for the start, and use `ptr::swap` without making references. Miri would pass both. The check asks for safe code because, without Miri, it's the only thing it can check. Miri is also only as good as the tests it runs: it found these two because the tests took those paths. It finds most UB on the paths the tests take, and for threads only in the interleavings it happens to try (stretch 2's test needs a `Barrier` so it sees the race every time); it isn't a proof.
