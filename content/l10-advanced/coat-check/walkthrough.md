<!-- stage: core -->
```rust
impl<T> Peg<T> {
    pub fn hang(&mut self, coat: T) -> Result<(), T> {
        // SAFETY: `self.coat` came from `Box::into_raw` in `new` and is only
        // freed in `drop`, so it points to a live `Option<T>`. We have
        // `&mut self`, so no other reference to it exists while this one does.
        let peg = unsafe { &mut *self.coat };
        if peg.is_some() {
            return Err(coat);
        }
        *peg = Some(coat);
        Ok(())
    }

    pub fn coat(&self) -> Option<&T> {
        // SAFETY: `self.coat` points to the live `Option<T>` that `new` boxed.
        // The reference we return borrows `self`, so nothing can change or
        // free the peg while it's in use.
        unsafe { (*self.coat).as_ref() }
    }

    pub fn take(&mut self) -> Option<T> {
        // SAFETY: `self.coat` points to the live `Option<T>` that `new` boxed,
        // and `&mut self` means nothing else is looking at it.
        unsafe { (*self.coat).take() }
    }
}

impl<T> Drop for Peg<T> {
    fn drop(&mut self) {
        // SAFETY: `self.coat` came from `Box::into_raw` and this is the only
        // place it's turned back into a `Box`, so the box is freed exactly
        // once. Dropping the box drops the coat on the peg, if any.
        drop(unsafe { Box::from_raw(self.coat) });
    }
}
```

Each block is as small as it can be: one dereference, with the decisions outside it. In `hang`, the `unsafe` part is only making the `&mut Option<T>`; checking for a coat and hanging one are ordinary safe code on that reference, and the borrow checker checks them as it always does.

Look at what the comments have in common. Each says where the pointer came from (`Box::into_raw`, so it's not null, properly aligned and points to an initialised `Option<T>`), why it's still alive (only `drop` frees it), and why nothing else is using the value (`&self` or `&mut self`). Those are the rules for a valid pointer in `std::ptr`'s docs, and `Box` and references keep them for you: that's what the types were doing all along.

`coat` is the interesting one. `&*p` gives a reference with any lifetime you like, so the compiler would accept one that outlives the peg. Here the signature ties it to `&self`, so the peg can't be dropped, or its coat taken, while the reference is around. Getting that lifetime right is your job the moment a raw pointer becomes a reference.

`Drop` matters because a raw pointer owns nothing as far as the compiler is concerned. Without it, every peg leaks its box and the coat in it. A `Drop` that calls `self.take()` drops the coat but still leaks the box: only `Box::from_raw` gives the memory back. Leaking isn't undefined behaviour, which is why the tests count drops and bytes to see it, and Miri reports it at the end of the run as "memory leaked".

The raw pointer has one more effect: `Peg` is no longer `Send` or `Sync`, so moving one to another thread is **E0277** "`*mut Option<String>` cannot be sent between threads safely". The compiler can't know what the pointer is for. Here it's a unique owner, just like a `Box`, so `unsafe impl<T: Send> Send for Peg<T> {}` would be sound, and that's the fourth superpower: an `unsafe impl` is your promise that the type keeps the trait's rules.

<!-- stage: stretch1 -->
```rust
impl<T> Carousel<T> {
    pub fn new(capacity: usize) -> Carousel<T> {
        assert!(capacity > 0, "a carousel needs at least one peg");
        let pegs: Box<[Option<T>]> = (0..capacity).map(|_| None).collect();
        Carousel {
            pegs: Box::into_raw(pegs).cast::<Option<T>>(),
            capacity,
            front: 0,
            len: 0,
        }
    }

    fn peg(&self, position: usize) -> *mut Option<T> {
        let index = (self.front + position) % self.capacity;
        // SAFETY: `index` is less than `capacity`, so the pointer stays inside
        // the allocation of `capacity` pegs that `pegs` points into.
        unsafe { self.pegs.add(index) }
    }

    pub fn hang(&mut self, coat: T) -> Result<(), T> {
        if self.len == self.capacity {
            return Err(coat);
        }
        let peg = self.peg(self.len);
        // SAFETY: `peg` is inside the allocation, and it's the peg just behind
        // the queue, which holds `None`, so `write` not dropping it loses nothing.
        unsafe { peg.write(Some(coat)) };
        self.len += 1;
        Ok(())
    }

    pub fn hand_back(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let peg = self.peg(0);
        // SAFETY: `peg` is inside the allocation and nothing else is using it
        // while we have `&mut self`. `read` copies the coat out and leaves the
        // same bits on the peg; the `write` straight after puts `None` there
        // without dropping those bits, so the coat has exactly one owner.
        let coat = unsafe {
            let coat = peg.read();
            peg.write(None);
            coat
        };
        self.front = (self.front + 1) % self.capacity;
        self.len -= 1;
        coat
    }

    pub fn front(&self) -> Option<&T> {
        // SAFETY: the peg at the hatch is inside the allocation and, like
        // every peg, holds a valid `Option<T>`; the reference borrows `self`,
        // so nothing can write to the peg meanwhile.
        unsafe { (*self.peg(0)).as_ref() }
    }
}

impl<T> Drop for Carousel<T> {
    fn drop(&mut self) {
        let pegs = ptr::slice_from_raw_parts_mut(self.pegs, self.capacity);
        // SAFETY: `pegs` and `capacity` are the pointer and length that
        // `Box::into_raw` gave us in `new`, and this is the only place they're
        // made back into a box, so it's freed once.
        drop(unsafe { Box::from_raw(pegs) });
    }
}
```

`capacity`, `len` and `is_empty` just return fields. The private `peg` method keeps the ring arithmetic and the one `add` in a single place, and it's sound for any `position`: the `%` means the pointer is always inside the allocation, so no caller can get it wrong.

`read` and `write` are where raw pointers stop being references with the checks off. `read` doesn't move anything: it copies bits, and afterwards there are two `Option<T>`s that each think they own the coat. The `write(None)` straight after ends that, without running the old value's destructor, which would free the coat we just handed back. Leave out the `write(None)` and the coat is dropped twice, once by whoever it was handed to and again by `drop`. `std::ptr::replace(peg, None)` does both steps in one call, and `(*peg).take()` does too, through a reference; both are fine here, and the stage asks for `read` and `write` so you've seen the two halves.

`hang` uses `write` because a peg outside the queue holds `None`. On a peg with a coat, `write` would leak it. And `drop` relies on the same thing the other way: making the box again drops all `capacity` pegs, so a peg outside the queue must never still hold a coat that's been handed back. That rule is stretch 3.

The pointer never leaves the type. Every public method gives out a value or a reference tied to `&self`, so code outside the module can't keep a pointer past `drop`.

<!-- stage: stretch2 -->
```rust
impl<T> Carousel<T> {
    pub fn hang(&mut self, coat: T) -> Result<(), T> {
        if self.len == self.capacity {
            return Err(coat);
        }
        // SAFETY: we've just checked the carousel isn't full.
        unsafe { self.hang_unchecked(coat) };
        Ok(())
    }

    /// Hangs `coat` at the back of the queue without checking for room.
    ///
    /// # Safety
    ///
    /// The carousel must not be full: `self.len()` must be less than
    /// `self.capacity()`. On a full carousel this writes over the coat at
    /// the hatch without dropping it, and the count goes past the number of
    /// pegs.
    pub unsafe fn hang_unchecked(&mut self, coat: T) {
        let peg = self.peg(self.len);
        // SAFETY: `peg` is inside the allocation. The caller promised the
        // carousel isn't full, so the peg just behind the queue is not in the
        // queue, and by the invariant it holds `None`.
        unsafe { peg.write(Some(coat)) };
        self.len += 1;
    }

    pub fn get(&self, position: usize) -> Option<&T> {
        if position < self.len {
            // SAFETY: we've just checked `position` is less than `len`.
            Some(unsafe { self.get_unchecked(position) })
        } else {
            None
        }
    }

    /// The coat `position` places behind the hatch, without checking that
    /// there is one.
    ///
    /// # Safety
    ///
    /// `position` must be less than `self.len()`.
    pub unsafe fn get_unchecked(&self, position: usize) -> &T {
        // SAFETY: `self.peg` gives an aligned pointer inside the allocation,
        // and by the invariant every peg there holds a valid `Option<T>`. The
        // reference borrows `self`, so nothing can write to the peg meanwhile.
        let peg = unsafe { &*self.peg(position) };
        // SAFETY: the caller promised `position` is less than `len`, so the
        // peg is in the queue, and by the invariant it holds `Some`.
        unsafe { peg.as_ref().unwrap_unchecked() }
    }

    pub fn front(&self) -> Option<&T> {
        self.get(0)
    }
}
```

An `unsafe fn` moves a check from the function to its caller. The `# Safety` section is the contract, written for the person calling it, and every caller's `// SAFETY:` comment answers it. Here the answers are trivial, the line above, which is the point of a safe wrapper: the unsafe function's promise is kept in one place, and everyone else calls `get` and `hang`.

Notice that `get_unchecked`'s promise doesn't mention memory at all. The pointer arithmetic is safe for any position, thanks to the `%`; what's at stake is `unwrap_unchecked` on a `None`. A `# Safety` section names the conditions the caller can check from outside, `position < self.len()`, not the internals that make them matter.

The two inner blocks get a comment each, which is what `unsafe_op_in_unsafe_fn` is for: being inside an `unsafe fn` says the caller has promised something, not that every line is fine. Keeping each unsafe operation in its own block makes you say which promise covers it.

Was it worth it? The checks skipped are one comparison each. `unsafe fn` earns its place where a caller really can't afford the check, as with `slice::get_unchecked` in a hot loop, or where only the caller can know, as with `Box::from_raw`.

<!-- stage: stretch3 -->
```rust
/// A carousel of pegs: coats go on at the back of the queue and come off at
/// the hatch, oldest first, going round and round a fixed ring of pegs.
///
/// # Invariants
///
/// - `pegs` points to the first of `capacity` `Option<T>`s, all in one
///   allocation made by `Box::into_raw` in `new` and freed only in `drop`.
///   `capacity` is at least 1.
/// - `front` is less than `capacity`, and `len` is at most `capacity`.
/// - The `len` pegs starting at `front`, going round past the last peg to
///   the first, hold `Some`. Every other peg holds `None`.
pub struct Carousel<T> { /* as before */ }
```

```rust
pub fn pass_over(&mut self) {
    // Moving `front` on alone would leave the coat behind on a peg
    // outside the queue, and bring an empty peg into it. Move the coat.
    if let Some(coat) = self.hand_back() {
        let hung = self.hang(coat);
        debug_assert!(hung.is_ok(), "hand_back has just freed a peg");
    }
}
```

The starter's `pass_over` moved `front` on by one, which is what the rail does. On a full carousel that's right: every peg is in the queue, and turning the ring is the same queue starting one later. On a carousel of four with three coats it isn't: the coat that was at the hatch is now on a peg outside the queue, still `Some`, and the empty fourth peg is now in it. The third invariant is false, and every `// SAFETY:` comment that leans on it with it. `get(2)` unwraps a `None`; `hang` writes over the stranded coat and leaks it; `hand_back` gives `None` while `len` says there's a coat; and `count_coats` disagrees with `len`, which is how the tests see it without relying on anything undefined.

None of that needed an `unsafe` keyword in `pass_over`. This is the Rustonomicon's point in "Working with unsafe": code that relies on invariants of a struct's fields makes the whole module unsafe to change, not only the blocks marked `unsafe`. Privacy is the boundary. The fields are private, so only this module and the modules inside it, `lost_property` among them, can break the invariant, and that's the code to review whenever one of the `unsafe` blocks changes. A safe public method that can break it makes the type unsound: safe code anywhere could cause undefined behaviour through it.

The fix uses the two methods that already keep the invariant, so it needs no `unsafe` and no new reasoning. It moves one coat, which for a ring is cheap; an optimised version could just turn `front` when the carousel is full, with a comment saying why that's the one case where it's allowed.

The `# Invariants` section is the thing every `// SAFETY:` comment can now say "by the invariant" about. Writing it down is how the next person to touch the module knows which rules they're agreeing to.
