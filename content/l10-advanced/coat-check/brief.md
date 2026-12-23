The Lantern Rooms is a music venue with a cloakroom by the door, and on a busy night the cloakroom runs on a carousel: a loop of pegs on a rail that only turns one way. The attendant hangs each coat on the next free peg, and at the end of the night the rail brings them round to the hatch in the order they came in. Over four stages you'll build the cloakroom on raw pointers: one peg first, then the ring of pegs, then the `unsafe` functions that skip a check when the caller promises it isn't needed, and finally the rule that every one of those `unsafe` blocks depends on.

None of this needs `unsafe`. A `Box`, a `Vec` and ordinary indexing would do the same job, safely. The point is to do by hand, once, what those types do for you, and to see exactly what you have to promise when the compiler can't check it for you.

**The crate.** A library with no dependencies, edition 2021. Keep everything you write in `src/lib.rs`, since some of the checks read that file; the one exception is stretch 3's fix, which goes in the file it's in, `src/lost_property.rs`. The top of `src/lib.rs` turns three lints into errors:

```rust
#![deny(
    clippy::undocumented_unsafe_blocks,
    clippy::missing_safety_doc,
    unsafe_op_in_unsafe_fn
)]
```

- `clippy::undocumented_unsafe_blocks` wants a `// SAFETY:` comment on the line before every `unsafe` block (or before the statement it's part of), saying why the code inside is fine. Each stage has a clippy check, so it applies from the first `unsafe` you write. Clippy only looks for the `// SAFETY:` marker here and the `# Safety` heading below, not at what you write after them: that part is for the person reading the code, and it's the part that matters.
- `clippy::missing_safety_doc` wants a `# Safety` section in the docs of every public `unsafe fn`. Stretch 2 is where you meet it.
- `unsafe_op_in_unsafe_fn` is the compiler's own lint, and it makes the build fail, not only clippy: inside an `unsafe fn`, each unsafe operation still needs an `unsafe` block of its own. Stretch 2 again.

**Miri.** Every stage's tests also run under Miri, an interpreter for Rust that checks each pointer access as it happens and stops with a report when the code does something undefined. It needs a nightly toolchain, pinned to one date. Install it, and run it yourself, with:

```
rustup toolchain install nightly-2026-12-23 --profile minimal --component miri,rust-src
cargo +nightly-2026-12-23 miri test
```

The Miri check runs once the stage's other checks pass. Where the nightly isn't installed, it shows as skipped with that command, and the other checks decide the stage. Miri is slow, many times slower than a normal run, so the tests it runs are small. Leaky tap, the next challenge, is about what Miri finds; here it's a safety net under the tests.

<!-- stage: core -->
**What `unsafe` allows.** Unsafe Rust lets you take five actions that safe Rust doesn't, which the Rust Book calls the unsafe superpowers:

1. Dereference a raw pointer.
2. Call an unsafe function or method.
3. Access or modify a mutable static variable.
4. Implement an unsafe trait.
5. Access fields of `union`s.

All but the fourth happen inside an `unsafe` block; the fourth is written `unsafe impl`, as in `unsafe impl Send for Thing {}`. For a union, it's reading a field that's unsafe: assigning to one is safe.

The Reference's list of unsafe operations today is longer: it also counts calling a function marked with `#[target_feature]` from code without those features, declaring an `extern` block, which from the 2024 edition must be written `unsafe extern`, and applying an unsafe attribute such as `no_mangle`, which the 2024 edition makes you write as `#[unsafe(no_mangle)]`. Pocket translator meets those last two.

**What it doesn't allow.** Everything else. The borrow checker still checks every reference inside the block, the types still have to match, and indexing a slice is still bounds-checked. `unsafe` doesn't switch anything off. It's you telling the compiler "I've checked the rules you can't check here", and if you're wrong, the behaviour of the whole program is undefined: not a crash you can count on, but anything at all, including passing its tests.

**Raw pointers.** `*const T` and `*mut T` are pointers with none of a reference's guarantees: one may be null, may point at memory that's been freed, and has no lifetime for the borrow checker to follow. Making one is safe; reading or writing through one is the first superpower:

```rust
let mut biscuits = 12;
let tin: *mut i32 = &mut biscuits;      // a reference turns into a raw pointer: safe

// SAFETY: `tin` points to `biscuits`, which is alive, and nothing else is
// using it while we read it.
let count = unsafe { *tin };
```

Without the `unsafe` block that's **E0133** "dereference of raw pointer is unsafe and requires unsafe block". `*p` reads the value, `&*p` and `&mut *p` make a reference to it (whose lifetime you choose, so choose one the pointer really is good for), and `(*p).method()` calls a method on it.

**A pointer that owns something.** `Box::into_raw` gives up a box and hands you a `*mut T` to its value on the heap. Nothing frees that memory now: you're responsible for it, and the way back is `Box::from_raw`, which is `unsafe`, because calling it twice on one pointer frees the memory twice:

```rust
let note: *mut String = Box::into_raw(Box::new("back at three".to_string()));
// ... the String stays on the heap, read and written through `note` ...

// SAFETY: `note` came from `Box::into_raw` and hasn't been made back into a
// box, so this is the only owner it will ever have.
drop(unsafe { Box::from_raw(note) });
```

A struct that keeps a pointer like that needs a `Drop` impl to free it, because the compiler doesn't know the struct owns anything.

**Safety comments.** With `clippy::undocumented_unsafe_blocks` denied, an `unsafe` block with no comment fails the clippy check with:

```
error: unsafe block missing a safety comment
  --> src/lib.rs:50:9
   |
50 |         unsafe { (*self.coat).as_ref() }
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: consider adding a safety comment on the preceding line
```

The comment is the line before, starting `// SAFETY:`, and it says why each rule the operation needs is met: why the pointer is alive, and why nothing else is using what it points to.

**The peg.** The starter's `src/lib.rs` has a `Peg<T>` that holds at most one coat. Its one field is a raw pointer to an `Option<T>` on the heap, and `new` (written for you) boxes a `None` and keeps the pointer:

```rust
pub struct Peg<T> {
    coat: *mut Option<T>,
}

impl<T> Peg<T> {
    pub fn new() -> Peg<T>                              // written for you
    pub fn hang(&mut self, coat: T) -> Result<(), T>
    pub fn coat(&self) -> Option<&T>
    pub fn take(&mut self) -> Option<T>
}

impl<T> Drop for Peg<T>                                 // yours to add
```

- `hang` puts the coat on an empty peg and gives `Ok(())`, or gives the coat straight back in `Err(coat)` if the peg already has one.
- `coat` lends out the coat on the peg, or gives `None`.
- `take` takes the coat off and gives it to you, leaving the peg empty, or gives `None`.
- `Drop` frees the box `new` made, and with it any coat still on the peg.

Do each through the pointer, in an `unsafe` block with a `// SAFETY:` comment. A check reads `src/lib.rs` and fails until it has the word `unsafe` in it (comments aside), so a peg rebuilt on a `Box` won't pass the stage.

```rust
let mut peg = Peg::new();
peg.hang("navy duffel")?;
assert_eq!(peg.coat(), Some(&"navy duffel"));
```

On the starter every test fails with a message such as "not yet implemented: read the peg at 0x1012a24c0" (the address is different every run). The coats in the tests are `&'static str`s, and one test uses a `Tally`, a coat from `tests/common/mod.rs` that counts how many times it's dropped. Without a `Drop` impl that test fails with "dropping the peg should drop the coat on it exactly once: does Peg have a Drop impl?".

A `Drop` that empties the peg with `take` but never frees the box passes that test and still leaks. The stage's second test file, `tests/core_freed.rs`, catches it: it installs a global allocator that hands every request to the system's and counts, for its own thread, the bytes not yet freed, and checks that making a peg, using it and dropping it leaves that count where it was. If not, it fails with "the peg's box was never freed: does Drop turn the pointer back into a Box?". That file doesn't run under Miri, which finds leaks for itself and reports them as "error: memory leaked", with where the memory was allocated.

<!-- stage: stretch1 -->
Now the carousel: a fixed number of pegs in a ring, all in one allocation, with the coats queueing round it. Write it in `src/lib.rs`, with these fields exactly as they are here, because stretch 3 adds code that uses them:

```rust
pub struct Carousel<T> {
    pegs: *mut Option<T>,   // the first of `capacity` pegs, from Box::into_raw
    capacity: usize,        // how many pegs
    front: usize,           // which peg is at the hatch: the oldest coat
    len: usize,             // how many coats are hanging
}

impl<T> Carousel<T> {
    pub fn new(capacity: usize) -> Carousel<T>
    pub fn capacity(&self) -> usize
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
    pub fn hang(&mut self, coat: T) -> Result<(), T>
    pub fn hand_back(&mut self) -> Option<T>
    pub fn front(&self) -> Option<&T>
}

impl<T> Drop for Carousel<T>
```

- `new` makes `capacity` empty pegs. A carousel of 0 pegs panics with the message `a carousel needs at least one peg`.
- `hang` puts the coat on the peg just behind the last coat in the queue, going round from the last peg to the first, and gives `Ok(())`; on a full carousel it gives the coat back in `Err(coat)`.
- `hand_back` takes the coat at the hatch, the one that's been hanging longest, and the next coat comes round to the hatch. On an empty carousel it gives `None`.
- `front` lends out the coat at the hatch, or gives `None`.
- `Drop` frees the pegs, and drops every coat still hanging.

No method hands out a raw pointer: the rest of the program sees only references and values, so the pointer can't be misused from outside.

**A boxed slice of pegs.** `Option<T>` isn't `Clone` unless `T` is, so `vec![None; n]` won't build for any `T`. Collecting does, and it can collect straight into a boxed slice, `Box<[Option<T>]>`. `Box::into_raw` on that gives a `*mut [Option<T>]`, a pointer that carries the length too; `.cast::<Option<T>>()` turns it into a plain pointer to the first element. To free it, put the length back with `std::ptr::slice_from_raw_parts_mut` (safe: it only builds the pointer) and make it a box again. On a shelf of jars:

```rust
let shelf: Box<[Option<u8>]> = (0..6).map(|_| None).collect();
let first: *mut Option<u8> = Box::into_raw(shelf).cast::<Option<u8>>();

// later, once:
let whole = std::ptr::slice_from_raw_parts_mut(first, 6);
// SAFETY: `first` and 6 are the pointer and length `Box::into_raw` gave us,
// and this is the only place the shelf is made back into a box.
drop(unsafe { Box::from_raw(whole) });
```

**Moving along and moving values.** Three methods on raw pointers, all `unsafe`, do the work:

- `p.add(n)` is a pointer `n` elements further on. The result must stay inside the same allocation (one past its end is allowed, as long as you don't read or write there).
- `p.read()` gives you a bitwise copy of the value at `p`, and leaves the same bits where they were. For a `String`, that's two values owning one heap buffer: if both are ever dropped, it's freed twice. `p` must be aligned and point to an initialised value of its type, which every peg is, holding `Some` or `None`.
- `p.write(value)` puts `value` at `p` without reading or dropping what was there before. On a slot holding a coat, that coat is never dropped: a leak.

So taking a value out is a `read` followed straight away by a `write` of something to replace it, and putting a value in with `write` is only right where there's nothing to drop:

```rust
let jar: *mut Option<u8> = first.add(2);   // inside an unsafe block, with its SAFETY comment
let biscuit = jar.read();                   // the jar's contents, copied out
jar.write(None);                            // and the jar emptied, without dropping the copy
```

Use `add` to reach the pegs, and `read` and `write` to move coats on and off them; a check reads `src/lib.rs` for all three. `std::ptr::read(p)` and `std::ptr::write(p, value)` are the same functions, and pass the check too.

The coats here are `&'static str`s, numbers and `Tally`s, none of them on the heap, so a coat dropped twice is counted, not freed twice. One test hangs three `Tally`s and counts the drops as a coat is handed back and the carousel dropped: "two coats were still hanging, so dropping the carousel should drop two: fewer means it doesn't drop its coats, more means it dropped one that had been handed back". A `hand_back` that reads a coat out and leaves it on the peg too shows up there as `left: 3`, `right: 2`. With a `String` it would be undefined behaviour, the same heap buffer freed twice.

As in the core, `tests/stretch1_freed.rs` counts bytes with its own allocator, and fails with "the carousel's pegs were never freed: does Drop turn the pointer back into a boxed slice?" if `Drop` hands the coats back without freeing the pegs.

One mistake no test can catch cleanly: leave the `%` out of the ring arithmetic and `add` goes past the end of the allocation. That's undefined behaviour, and on the stable toolchain the test binary may crash (cargo reports "signal: 10, SIGBUS", SIGSEGV or SIGABRT), may hang until the runner stops it after 30 seconds, or may even pass. When it crashes, the runner says "The test run stopped before it finished: the test program crashed or was aborted, so some tests have no result.", names the tests that hadn't finished, which show as not run, and ends with cargo's line naming the signal. Miri says what happened: "Undefined Behavior: memory access failed: attempting to access 16 bytes, but got alloc50007+0x20 which is at or beyond the end of the allocation of size 32 bytes".

<!-- stage: stretch2 -->
`hang` checks there's a free peg every time, and a `get` that looks down the queue would check the position every time. A caller who already knows the answer, say inside a loop up to `len()`, can skip the check, if they promise. That promise is what an `unsafe fn` is.

**`unsafe fn`.** Putting `unsafe` before `fn` means "calling this is unsafe": the caller has to keep a promise the function can't check, and the only way to call it is in an `unsafe` block. The promise goes in a `# Safety` section of the docs, and the caller's `// SAFETY:` comment says why it's kept. On a tea urn:

```rust
impl Urn {
    /// Pours a cup without checking the urn has any tea left.
    ///
    /// # Safety
    ///
    /// `self.cups_left()` must be at least 1.
    pub unsafe fn pour_unchecked(&mut self) -> Cup {
        self.cups_left -= 1;
        // SAFETY: the caller promised there was a cup left, so this cup is
        // inside the urn's allocation and holds a `Cup`, a `Copy` type.
        unsafe { self.cups.add(self.cups_left).read() }
    }
}

// SAFETY: we've just filled the urn, so there are cups in it.
let cup = unsafe { urn.pour_unchecked() };
```

With `clippy::missing_safety_doc` denied, a public `unsafe fn` with no `# Safety` section fails the clippy check with "error: unsafe function's docs are missing a `# Safety` section". `unsafe fn` used to do two jobs: it said callers must keep a promise, and it let the body do unsafe operations anywhere without a block. The `unsafe_op_in_unsafe_fn` lint takes the second job away (it warns by default from the 2024 edition; in 2021 it's off unless you turn it on, as this crate does). With it denied, an unsafe operation in the body with no block of its own stops the build with **E0133** "call to unsafe function `...` is unsafe and requires unsafe block", or "dereference of raw pointer is unsafe and requires unsafe block", and the note "an unsafe function restricts its caller, but its body is safe by default". Each of those inner blocks needs its own `// SAFETY:` comment.

`Option::unwrap_unchecked` is one you'll want: it gives the value in a `Some` without checking, and calling it on a `None` is undefined behaviour.

Add these to `Carousel`:

```rust
pub unsafe fn get_unchecked(&self, position: usize) -> &T
pub unsafe fn hang_unchecked(&mut self, coat: T)
pub fn get(&self, position: usize) -> Option<&T>
```

- `get_unchecked(position)` lends out the coat `position` places behind the hatch, where 0 is the coat at the hatch. Its caller promises that `position` is less than `len()`.
- `hang_unchecked` hangs the coat at the back of the queue, as `hang` does. Its caller promises the carousel isn't full.
- `get` is the safe way in: the coat at `position`, or `None` if the queue isn't that long. It checks, then calls `get_unchecked`.
- `hang` stays as it was for its callers, and now checks for room and calls `hang_unchecked`.

Each `unsafe fn` has a `# Safety` section saying what the caller must promise, and each of `get` and `hang` has a `// SAFETY:` comment saying why it keeps that promise.

```rust
let coat = carousel.get(1);                        // Option<&&str>
// SAFETY: the carousel has three coats, so place 2 is in the queue.
let last = unsafe { carousel.get_unchecked(2) };   // &&str
```

The tests call the two `unsafe fn`s inside `unsafe` blocks. If either isn't marked `unsafe`, those blocks have nothing unsafe in them, and the clippy check fails with "error: unnecessary `unsafe` block". The tests can't see whether `get` and `hang` call the unchecked versions: that's asked for, not checked.

<!-- stage: stretch3 -->
Every `// SAFETY:` comment you've written leans on something the compiler doesn't know: that the pegs in the queue hold `Some` and every other peg holds `None`, that `front` and `len` describe the queue, that `pegs` points to `capacity` pegs. Those are the carousel's **invariants**: what must be true of a `Carousel` whenever no method of it is running. Each method may assume them on the way in, and must leave them true on the way out.

Unsafe code doesn't only depend on the `unsafe` blocks. A method with no `unsafe` in it that sets `len` or `front` wrongly breaks the invariant, and then an `unsafe` block that was right yesterday reads an empty peg as a coat. Privacy is what keeps that inside one place: the fields are private, so only code in this module, and modules inside it, can touch them, and that's the code you have to check.

**Write the invariants down.** Give the `Carousel` struct's docs an `# Invariants` section that lists what must always hold, so the `// SAFETY:` comments can point to it. A test reads `src/lib.rs` and looks for a doc comment line (`///` or `//!`) with `# Invariants` in it, in any case; it can't check what you wrote under it.

**The front desk's methods.** The starter has a file you haven't used yet, `src/lost_property.rs`, with four methods the front desk wrote for the carousel. It isn't part of the crate until you add this line to `src/lib.rs`:

```rust
mod lost_property;
```

Until you do, the stage's tests fail to build: "no method named `pass_over` found". Once it's in, it compiles against your fields, which is why stretch 1 fixed their names and types. The methods are:

```rust
pub fn is_full(&self) -> bool
pub fn free_pegs(&self) -> usize
pub fn count_coats(&self) -> usize    // looks at every peg and counts the Somes
pub fn pass_over(&mut self)           // sends the coat at the hatch to the back of the queue
```

None of them is an `unsafe fn`, so any code at all may call any of them. One of them can break the invariant. Find which, and fix it so that it keeps the invariant every time it's called. Leave the other three as they are, and don't change any signature.

The tests use the methods and check the coats come back in the right order, that `count_coats()` always matches `len()`, and, with `Tally`s, that no coat is ever lost. Here's what the broken method lets safe code do: on a carousel of four with three coats, pass over once, then `carousel.get(2)`. In a debug build, the standard library's own check in `unwrap_unchecked` stops the program:

```
unsafe precondition(s) violated: hint::unreachable_unchecked must never be reached

This indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety.
thread caused non-unwinding panic. aborting.
```

That panic can't unwind, so it ends the whole test binary: the runner says the test run stopped before it finished, and names the tests that have no result. Miri reports it as:

```
error: Undefined Behavior: entering unreachable code
   --> src/lib.rs:217:18
    |
217 |         unsafe { peg.as_ref().unwrap_unchecked() }
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Undefined Behavior occurred here
```

Neither is guaranteed: in a release build the check isn't there, and the program just carries on with whatever it read. The stage's tests don't call `get` after `pass_over` for that reason; they find the bug through results that are wrong in a defined way.
