<!-- stage: core -->
The field becomes an atomic, and each method becomes one operation on it.

```rust
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Default)]
pub struct Booth {
    cars: AtomicU64,
}

impl Booth {
    pub fn new() -> Booth {
        Booth::default()
    }

    pub fn let_through(&self) -> u64 {
        self.cars.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn cars(&self) -> u64 {
        self.cars.load(Ordering::SeqCst)
    }
}
```

`fetch_add` returns the count from before this car, so this car's receipt is one more. Nothing can happen between the add and the read, because they're the same operation: two lanes can't both get the same old value back, so two cars can't get the same receipt.

The version that looks the same and isn't:

```rust
self.cars.fetch_add(1, Ordering::SeqCst);
self.cars.load(Ordering::SeqCst)          // another lane can add between these two
```

If lanes A and B both add before either loads, both load 2 and both cars get receipt 2. It's the check-then-act bug from Box office, with atomics instead of guards: each step is atomic, and the pair isn't. It passes the tests, because no test can put a lane between those two lines on cue, but it's wrong. When a decision depends on the current value, such as a booth that shuts once it has let 500 cars through, `fetch_add`'s return value often isn't enough. `compare_exchange(expected, new, ..)` changes the value only if it's still what you expected, and tells you if it wasn't, and `try_update` (called `fetch_update` in older code) wraps that in a retry loop around a closure that decides. Each try is still one atomic step.

An `RwLock<u64>` would pass the tests, and the check forbids it along with `Mutex`: it's a lock all the same, and every car is a writer, so it buys nothing here.

`SeqCst` is the right default. For a count like this one, `Relaxed` would give the same numbers: every ordering keeps `fetch_add` whole and its results distinct, and joining the lanes' threads makes their adds visible to the thread that joined them. What the orderings decide is what a thread may assume about *other* memory when it sees an atomic change, which matters when an atomic is used as a signal that something else is ready. That's for later; reach for `SeqCst` until then.

An atomic only ever guards one number. Two counts that must agree, like cars and takings, would be two atomics a lane could read between; that's a job for a `Mutex`.

<!-- stage: stretch1 -->
One field to keep the table, and one method that fills it if need be.

```rust
use std::sync::OnceLock;

pub struct PriceBoard {
    build: fn() -> PriceTable,
    table: OnceLock<PriceTable>,
}

impl PriceBoard {
    pub fn new(build: fn() -> PriceTable) -> PriceBoard {
        PriceBoard {
            build,
            table: OnceLock::new(),
        }
    }

    pub fn table(&self) -> &PriceTable {
        self.table.get_or_init(self.build)
    }

    pub fn price(&self, class: &str) -> Option<u64> {
        self.table().price(class)
    }
}
```

`get_or_init` takes anything it can call once to make the value. `self.build` is a function pointer, which can be called as often as you like, so it can go in as it is; `|| (self.build)()` says the same thing.

`OnceLock` is why the four-lane test sees one build. While the first lane's builder runs, the cell is marked as being filled, and the other three lanes wait inside `get_or_init` until it's done, then all four get the one table. Nothing else gets in, because "is it empty?" and "fill it" are one step inside the cell, the opposite of the two-step mistake core warned about. Written with `get` and `set` instead:

```rust
if self.table.get().is_none() {
    let _ = self.table.set((self.build)());   // two lanes can both get here
}
self.table.get().unwrap()
```

it still lends out one table, because `set` refuses the second value, but two lanes can both see an empty cell and both build. The tests hold one lane inside its builder while a second asks, so this version builds twice and fails.

`table` returns `&PriceTable` with the board's lifetime: the reference points into the board's own field, and the borrow checker knows the cell is never emptied while the board is borrowed. That's what a `Mutex<Option<PriceTable>>` can't do: it builds once too, but anything you lend out from it has to go when the guard does. (`Box::leak` gets round that by never dropping the table, and passes the tests: a lock and a leak, where a `OnceLock` does the job alone.) Building the table in `new` instead would also lend out one table, and the first test says it's built too early.

`OnceLock` is in a field here because every board has its own builder; the next stage is the case where the value is the same for the whole program.

<!-- stage: stretch2 -->
A `static` that holds a recipe, and a function that lends out what the recipe made.

```rust
use std::sync::LazyLock;

pub static STANDARD_PRICES: LazyLock<PriceTable> = LazyLock::new(|| PriceTable::parse(TARIFF));

pub fn standard_prices() -> &'static PriceTable {
    &STANDARD_PRICES
}
```

`&STANDARD_PRICES` is a `&LazyLock<PriceTable>`, and because the return type asks for a `&PriceTable`, the compiler goes through `LazyLock`'s `Deref`, as it does when a `&String` is passed where a `&str` is wanted. That deref is what runs the closure the first time. The reference is `&'static` because a `static` is never dropped.

The closure captures nothing, so it fits `LazyLock`'s default function type, `fn() -> T`. A closure that captured something couldn't go in a `static` anyway, since there's nothing at compile time for it to capture.

Why not stretch1's tool? `static STANDARD: OnceLock<PriceTable> = OnceLock::new();` compiles, and `STANDARD.get_or_init(|| PriceTable::parse(TARIFF))` inside `standard_prices` works. But then the recipe is in the function, not in the static, and every place that reads the static has to know it and pass it. `LazyLock` keeps the value and the way to make it together, so the static can't be read any other way. `OnceLock` earns its place when the value turns up at run time, say from a settings file `main` has read, and `set` is called once, or when, as with the boards, each value of a struct gets its own.

A `LazyLock` in a static is global state, and every test in the binary shares it. That's harmless here because the table is only read. A static that tests change is a different story: one test's changes show up in another's, and whether they do depends on the order the tests run in. Keep shared statics read-only once they're built, or give each test values of its own, as stretch1's builders did.

<!-- stage: stretch3 -->
A thread-local tally, and three functions that each touch this thread's copy.

```rust
use std::cell::Cell;

thread_local! {
    static TALLY: Cell<u32> = const { Cell::new(0) };
}

pub fn count_car() {
    TALLY.set(TALLY.get() + 1);
}

pub fn cars_this_lane() -> u32 {
    TALLY.get()
}

pub fn close_lane() -> u32 {
    TALLY.take()
}
```

`TALLY` is a `LocalKey<Cell<u32>>`, a key that finds this thread's copy. `get`, `set` and `take` are shorthand for `with`: `TALLY.with(|tally| tally.set(tally.get() + 1))` does the same as `count_car`. `take` swaps in `Cell`'s default, 0, and returns what was there, so closing a lane is one step. A `RefCell<u32>` would work too, but a `Copy` number is what `Cell` is for.

`count_car` reads and then writes, and here that's fine, unlike core's two steps on an atomic: no other thread can ever reach this `Cell`, so nobody can get in between. That's also why a `Cell` is allowed. A `thread_local!` value doesn't have to be `Sync`, because it's never shared, and doesn't need to be `Send` either, because it's made and dropped on the same thread.

Keeping the `Mutex` list, or a `Mutex<HashMap<ThreadId, u32>>` in a `LazyLock`, passes every test, as the starter did: each thread really does see its own count. The check is what catches it, because the lesson is not paying for a lock nobody needs. (The check passes if `thread_local!` appears anywhere outside a comment, even in a string, so the check alone doesn't prove the tally is a thread-local.)

The price is that a thread-local is invisible from outside its thread. There's no way to ask what lane 3's tally is from lane 1: lane 3 has to hand it over, which is why `close_lane` returns the count and the tests add up what each lane's thread returns when it's joined. Use thread-locals for scratch space each thread reuses, per-thread caches, and counts that are merged at the end; when other threads need to see the value while it changes, it's shared state, and that's an atomic or a lock.
