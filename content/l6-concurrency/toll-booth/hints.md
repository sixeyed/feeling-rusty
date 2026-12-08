<!-- stage: core -->
The `Mutex` guards a single number, and `let_through` does two things to it under one guard: it adds a car, and it reads the count to make the receipt. Without a lock, what keeps another lane out from between those two?

---

`AtomicU64` from `std::sync::atomic` is changed through `&self`, so the field changes type and nothing else about `Booth` does; it implements `Default`, so the derive still works. Every operation takes an `Ordering`: `SeqCst`. Of the operations in the brief, one both changes the number and tells you something about it, in a single step.

---

The field, the `use` line and the two method bodies in `src/lib.rs` change. `cars` is a single read. In `let_through`, the receipt comes from the value that one changing operation hands back, not from a second look at the atomic.

<!-- stage: stretch1 -->
`table` returns a reference, so the table it lends out has to outlive the call, which means the board has to own it. But `new` mustn't build it. What sort of field can the board have that starts empty and is filled, once, by whichever lane asks first?

---

`std::sync::OnceLock<PriceTable>`, made empty in `new`. Its `get_or_init` takes something it can call to make the value, and runs it only if the cell is still empty, however many threads ask at once. A `fn() -> PriceTable` is something it can call.

---

`PriceBoard` gains a field, which `new` makes empty. `table` is the only method that touches it, and the `build` field the board already has is all it needs to fill it. `price` stops building anything and goes through `table`.

<!-- stage: stretch2 -->
A `static`'s initialiser runs at compile time, and building a `PriceTable` can only happen while the program runs. What can a `static` hold that is itself made at compile time but makes the table later?

---

`std::sync::LazyLock<PriceTable>`: `LazyLock::new` is a `const fn`, and the function you give it runs on first use. A `LazyLock<T>` derefs to `T`, and a `static` lives for the whole program, so a borrow of what's inside it is `&'static`.

---

`STANDARD_PRICES` goes in `src/stretch2.rs`, and its initialiser is a function that makes the table from `TARIFF` the way the starter's `standard_prices` did. `standard_prices` then builds nothing: it borrows the table out of the static, going through the deref.

<!-- stage: stretch3 -->
No lane ever reads another's tally, yet every car in every lane takes the one lock. If each thread had a counter that no other thread could see, what would there be left to lock?

---

`thread_local!` gives every thread its own copy of a `static`, made fresh the first time the thread uses it. You reach it with `with`, or, for a `Cell`, the key's own `get`, `set`, `take` and `replace`; a `Cell<u32>` can be changed through the `&` that `with` lends.

---

In `src/stretch3.rs`, the list, its lock and the `ThreadId` lookups go, and a `thread_local!` block declares the tally, starting at 0. Each of the three functions then works on the current thread's tally only: one adds to it, one reads it, and one takes it, leaving 0 behind.
