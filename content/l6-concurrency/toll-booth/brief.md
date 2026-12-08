The toll booth at the end of Fellgate bridge has four lanes, and each lane runs on a thread of its own. Its library works and its tests pass. But it counts cars behind a `Mutex`, builds its price table from scratch every time anyone asks for a price, and keeps every lane's tally in one list behind a lock. Each of those jobs has a lighter tool made for it, and this challenge swaps them in, one stage and one file at a time. The code is right already; what changes is how it's built.

<!-- stage: core -->
`src/lib.rs` has the booth:

```rust
#[derive(Debug, Default)]
pub struct Booth                      // fields private: the count of cars, in a Mutex<u64>
impl Booth {
    pub fn new() -> Booth             // no cars yet
    pub fn let_through(&self) -> u64  // counts one car, and returns its receipt number
    pub fn cars(&self) -> u64         // how many cars so far
}
```

The receipt number is the car's place in the day: 1 for the first car through, 2 for the second, whichever lane it's in.

```rust
let booth = Booth::new();
booth.let_through()   // 1
booth.let_through()   // 2
booth.cars()          // 2
```

A whole `Mutex` around one number is a lot of machinery: a lock to take, a guard to hold, poisoning to think about. For a single integer that threads share, the standard library has *atomics*, in `std::sync::atomic`: `AtomicU64`, `AtomicUsize`, `AtomicBool`, `AtomicI32` and more. An atomic is a number that any thread can read or change through a plain `&` reference, with no lock, because each operation on it is *atomic*: it happens all at once, and no other thread can see it half done or get in the middle of it. That's interior mutability, like a `Cell`, but an atomic is `Sync`, so it can be shared between threads, through an `Arc`, a `&` or a `static`. `AtomicU64::new` is a `const fn`, so an atomic can sit in a `static` with no `Arc` and no `Mutex` around it.

Here are the operations you need, on something that isn't a toll booth:

```rust
use std::sync::atomic::{AtomicU32, Ordering};

static ON_LOAN: AtomicU32 = AtomicU32::new(0);           // books out of the library

let before = ON_LOAN.fetch_add(3, Ordering::SeqCst);     // lends 3 books: adds 3, and returns the value from before
ON_LOAN.fetch_sub(1, Ordering::SeqCst);                  // one comes back
let now = ON_LOAN.load(Ordering::SeqCst);                // reads it: 2
```

`fetch_add` and `fetch_sub` change the value and hand back what it was just before, in one operation. They wrap round on overflow, as `wrapping_add` does, rather than panic. `store(value, ordering)` sets it.

Every operation takes an `Ordering`, the one from `std::sync::atomic`, not `std::cmp`'s. It isn't about the atomic itself: every ordering keeps each operation on the atomic whole. It's about the program's other memory, the writes other threads made before or after, and what this thread is guaranteed to see of them. `Ordering::SeqCst` is the strongest: every `SeqCst` operation in the program happens in one order that all the threads agree on. Use `SeqCst` until you have a reason not to. A plain counter that nothing else depends on, like this one, would count just as exactly with `Relaxed`, the weakest; but choosing a weaker ordering means reasoning about the memory model, which is beyond this challenge.

An atomic makes *one* operation indivisible, not two in a row. Change it and then read it, or read it and then change it, and another lane can get in between, exactly as another window got in between Box office's two guards.

Replace the `Mutex<u64>` with an `AtomicU64`, and keep the three signatures. The core tests pass on the starter already; what doesn't is this stage's other check, a look at `src/lib.rs`: comments aside, neither `Mutex` nor `RwLock` may appear in it anywhere as a word, not in a `use` line, a type, or even a string, or the check says "src/lib.rs still has `Mutex`." (or "`RwLock`"). An `RwLock` would be a lock all the same. Clippy must be clean too.

On the way you may meet:

- **E0599** "no method named `lock` found for struct `Atomic<T>` in the current scope", with "method not found in `Atomic<u64>`". `AtomicU64` is another name for `Atomic<u64>`, and that's the one the compiler uses. **E0368** "binary assignment operation `+=` cannot be applied to type `Atomic<u64>`" is the same thing for `+=`.
- **E0061** "this method takes 2 arguments but 1 argument was supplied", "argument #2 of type `std::sync::atomic::Ordering` is missing".
- **E0433** "cannot find type `Ordering` in this scope", with "help: consider importing one of these enums". Two are listed; importing `std::cmp::Ordering` gives **E0308** "mismatched types", "expected `std::sync::atomic::Ordering`, found `std::cmp::Ordering`".

One test runs four lanes, each on a thread of its own with a fixed number of cars, and joins them all before checking the count. It runs under a helper, `within_two_seconds`, that fails the test with "still waiting after 2 seconds for ...: is something deadlocked?" if the work doesn't finish in time, or "the thread running ... panicked before answering" if it panics.

The tests can't make a lane get between two steps on cue, so they can't tell one operation from two. The rule holds all the same: every car gets a receipt number no other car has, however many lanes there are.

<!-- stage: stretch1 -->
Above the lanes is a price board. `src/lib.rs` has the booth's tariff and its price table:

```rust
pub const TARIFF: &str = "motorbike 120\ncar 250\nvan 400\nlorry 900";   // pence

pub struct PriceTable                                  // fields private: a HashMap of class to pence
impl PriceTable {
    pub fn parse(tariff: &str) -> PriceTable           // reads a tariff like TARIFF
    pub fn price(&self, class: &str) -> Option<u64>    // None if the tariff doesn't have it
}
```

and `src/stretch1.rs` has the board:

```rust
pub struct PriceBoard                                  // fields private: the function that builds its table
impl PriceBoard {
    pub fn new(build: fn() -> PriceTable) -> PriceBoard
    pub fn price(&self, class: &str) -> Option<u64>
}
```

`build` is the name of a function that makes the board's table, such as `fn standard() -> PriceTable { PriceTable::parse(TARIFF) }`. A `fn() -> PriceTable` is a function pointer, the type of a plain function's name, as `nothing` was in Pizza ovens' tests; the board keeps it in a field and calls it with `(self.build)()`. Every call to `price` builds a whole new table and throws it away afterwards.

Make the board build its table once, the first time anyone asks, and keep it. Add one method:

```rust
pub fn table(&self) -> &PriceTable     // the board's table, built on first use
```

- `new` builds nothing.
- The first call to `table` or `price`, from any thread, builds the table with `build`. Every call after that, from every thread, uses that one table.

```rust
let board = PriceBoard::new(standard);   // nothing built yet
board.price("car")                       // Some(250): builds the table
board.table().price("van")               // Some(400): the same table
```

`table` has to lend out a table that the board keeps, so it needs somewhere to keep one, and the place starts empty. `std::sync::OnceLock<T>` is a cell that starts empty and can be set once; after that it holds its value for good and lends it out as `&T`:

```rust
use std::sync::OnceLock;

struct Kiosk { menu: OnceLock<Vec<String>> }

let kiosk = Kiosk { menu: OnceLock::new() };
kiosk.menu.get()                                           // None: empty
let menu = kiosk.menu.get_or_init(|| vec![String::from("tea")]);   // runs the closure, keeps its Vec, lends it out
kiosk.menu.get_or_init(|| Vec::new());                     // set already: lends out the tea, runs nothing
kiosk.menu.set(Vec::new())                                 // Err(the Vec you passed): set already
```

- `get_or_init(f)` lends out the value, setting it with `f()` first if the cell is empty. If several threads call it on an empty cell at the same moment, only one `f` runs; the others wait until it has finished, and then all of them get its value. (If `f` panics, the cell stays empty, and the next caller tries again.)
- `get()` gives `Option<&T>`, and `set(value)` gives `Err(value)` back if the cell was set already.
- `OnceLock<T>` is `Sync` when `T` is `Send` and `Sync`, and `OnceLock::new` is a `const fn`.

Until `table` exists the tests stop with **E0599** "no method named `table` found for struct `PriceBoard` in the current scope", and once for `Arc<PriceBoard>`. After that you may meet:

- **E0515** "cannot return reference to temporary value", if `table` builds a table and lends it out in one expression, or "cannot return reference to local variable `t`" (with your variable's name) if it keeps the table in a variable first: either way the table is dropped when `table` returns. A `Mutex<Option<PriceTable>>` gets **E0515** "cannot return value referencing local variable", naming your guard: the reference would outlive the guard.
- **E0277** "expected an `FnOnce()` closure, found `PriceTable`", if you hand `get_or_init` a table rather than something that makes one. **E0599** "no method named `build` found for reference `&PriceBoard` in the current scope", "field, not a method", if you call `self.build()`.
- **E0277** "`OnceCell<PriceTable>` cannot be shared between threads safely", if you find `std::cell::OnceCell`: it's `OnceLock` for one thread, as `RefCell` is for `Mutex`, and its note says which to use.

Each test gives the board a builder of its own, which adds one to an `AtomicUsize` in a `static` each time it's called, so the test can count the builds. One test starts four lanes on threads of their own; each waits at a `Barrier` until all four are there, then asks for ten prices, under `within_two_seconds`. Another test's builder, on its first call, tells the test it's inside and then waits up to 300 milliseconds for a second call to say it has come in, and the test only sends a second lane to ask for the table once the first is inside the builder. Built more than once, the tests say "four lanes asked for prices at the same moment, and the table should still be built once" or "a second lane built the table while the first was still building it"; built in `new`, "PriceBoard::new shouldn't build the table: nobody has asked for a price yet". Another test gives two boards different builders, so a table shared by every board fails.

<!-- stage: stretch2 -->
Most of the program doesn't have a board: it wants the standard prices, from `TARIFF`, and `src/stretch2.rs` builds them every time it's asked:

```rust
pub fn standard_prices() -> PriceTable
```

The standard table is the same for the whole program, so it can be a `static`, built once. Change the module to this:

```rust
pub static STANDARD_PRICES: LazyLock<PriceTable>    // the table from TARIFF, built on first use
pub fn standard_prices() -> &'static PriceTable     // lends out the table in STANDARD_PRICES
```

The obvious thing doesn't compile. A `static`'s value is worked out by the compiler, before the program runs, so it can only call `const fn`s, and `PriceTable::parse` isn't a `const fn`: it fills a `HashMap` of `String`s, which a compile-time evaluation can't do:

- **E0015** "cannot call non-const associated function `PriceTable::parse` in statics", with the note "calls in statics are limited to constant functions, tuple structs and tuple variants", and a second note that points at this stage's tool. Building the `HashMap` yourself gets the same error for `HashMap::<String, u64>::new`.

`Mutex::new`, `AtomicU64::new` and `Vec::new` are `const fn`s, which is why Pizza ovens' tests could keep a `Mutex<Vec<ThreadId>>` in a `static`, and core's library an atomic.

`std::sync::LazyLock<T>` holds a function instead of a value, and runs it the first time anything uses the `LazyLock`, on whichever thread gets there first. Any thread that arrives while it's running waits for it, and it runs once; from then on every thread gets the value it made. `LazyLock::new` is a `const fn`, so it can go in a `static`, and `LazyLock<T>` derefs to `T`:

```rust
use std::sync::LazyLock;

static BANK_HOLIDAYS: LazyLock<Vec<String>> = LazyLock::new(|| {
    // runs once, the first time BANK_HOLIDAYS is used
    vec![String::from("1 Jan"), String::from("26 Dec")]
});

BANK_HOLIDAYS.len()          // 2: built here, and the call goes through the deref
BANK_HOLIDAYS.contains(&String::from("25 Dec"))   // false: no build this time
```

`LazyLock::new` takes a function with no arguments that returns the value: a closure that captures nothing, or a function's name. When to use which: `LazyLock` when the way to make the value is known where you define it, as here; `OnceLock` when the value only turns up while the program runs, or belongs to each value of a struct, as each board's table did. Before they were in the standard library, the `once_cell` and `lazy_static` crates did these jobs, and older code still uses them.

Until the static exists the tests stop with **E0432** "unresolved import `l6_toll_booth::stretch2::STANDARD_PRICES`", and **E0308** "mismatched types" where they expect a `&PriceTable` from `standard_prices`. After that you may meet:

- **E0308** "mismatched types", "expected fn pointer, found `PriceTable`", if `LazyLock::new` is given a table rather than something that makes one.
- **E0308** "expected `&PriceTable`, found `LazyLock<PriceTable>`", if `standard_prices` returns the static as it is.
- **E0515** "cannot return reference to temporary value", if you make it a `const`. A `const` is pasted in wherever it's used, as Weather station said, so each use is a new `LazyLock`; a `static` is one value in one place.

A `static` is shared by every test in the test program, whichever order they run in. These tests only read the table, and it never changes once it's built, so the order doesn't matter. They check that `standard_prices` lends out the table in `STANDARD_PRICES` every time, from four lanes that meet at a `Barrier` too: "standard_prices should lend out one table, not a new one each call".

<!-- stage: stretch3 -->
Each lane keeps a tally of its own cars, which `src/stretch3.rs` has:

```rust
pub fn count_car()               // adds one car to this thread's tally
pub fn cars_this_lane() -> u32   // this thread's tally: cars since it started, or since it last closed its lane
pub fn close_lane() -> u32       // returns this thread's tally, and starts it again at 0
```

The starter keeps every lane's tally in one list for the whole program, behind a `Mutex`, and each thread finds its own by its `ThreadId`. It works, and the tests pass on it already. But no lane ever reads another's tally, and still every car in every lane takes the same lock, and a lane's entry stays in the list after its thread has gone.

`thread_local!` declares a `static` that every thread has a copy of its own. A thread's copy is made from the initialiser the first time that thread uses it, and dropped when the thread ends. No other thread can see it, so nothing is shared and nothing needs a lock. Because each thread's copy only lives as long as its thread, you can't have a `&'static` to it: you reach it with `with`, which lends your closure a `&T` for the length of the call. To change it through that `&`, wrap it in a `Cell` or a `RefCell`, as in Band practice; they're fine here, because a thread-local is never shared.

```rust
use std::cell::RefCell;

thread_local! {
    static SEARCHES: RefCell<Vec<String>> = RefCell::new(Vec::new());   // every thread starts with its own, empty
}

SEARCHES.with(|searches| searches.borrow_mut().push(String::from("trains")));
SEARCHES.with_borrow(|searches| searches.len())   // 1 on this thread; 0 on any thread that hasn't pushed
```

Like `with_borrow` and `with_borrow_mut` for a `RefCell`, a thread-local `Cell` has `get`, `set`, `take` and `replace` on the static itself. An initialiser that's a constant expression can be written `const { ... }`, which saves a check on each use.

Make each lane's tally a thread-local. Keep the three signatures. This stage is checked by a look at `src/stretch3.rs`: comments aside, it must have `thread_local!` in it, written with its `!` and no space before it, as `cargo fmt` writes it, or the check says "src/stretch3.rs doesn't use `thread_local!` yet."

On the way you may meet:

- **E0594** "cannot assign to `*t`, which is behind a `&` reference" (with your closure's name for it), if the thread-local is a plain `u32` and you change it inside `with`.
- **E0599** "no method named `get` found for struct `LocalKey<u32>` in the current scope", with the note "the method was found for `LocalKey<Cell<T>>`". `LocalKey` is the type `thread_local!` gives the static.

The tests start lanes on threads of their own with `open_lanes`: each lane counts its cars, then waits at a `Barrier` until every lane has counted, so they're all open at once, then reads or closes its tally and hands it back from its thread. That's also how you'd total the lanes: a thread-local is invisible to other threads, so each lane has to hand its tally back, as Call centre's operators did.
