Wharfedale parcel depot sorts every parcel that comes in from the hub into a bay: the bay for its postcode area, or the heavy bay if it takes two people to lift. A parcel the sorter can't place is set aside for someone to deal with by hand. Some parcels never reach a bay, and nobody knows which, because the sorter says nothing about what it decides. This challenge gives it a voice, with the `log` crate and then `tracing`, and ends with a panic that has to be traced back to where it started.

`Cargo.toml` already has `log`: the sorter's authors added it, and use it for exactly one line. It also has a crate under `[dev-dependencies]`, `tracing-core`. A dev-dependency is built only for tests, examples and benchmarks, never for the library itself; stretch 2's test helper needs it, and nothing else does.

<!-- stage: core -->
`src/lib.rs` has the parcel and the sorter:

```rust
pub struct Parcel { pub id: String, pub postcode: String, pub weight_grams: u32, pub address: String }
impl Parcel {
    pub fn new(id: &str, postcode: &str, weight_grams: u32, address: &str) -> Parcel
}

pub const HEAVY_BAY: &str = "HV";

pub struct Sorter                                   // fields private
impl Sorter {
    pub fn new(routes: &[(&str, &str)]) -> Sorter   // each route is (postcode area, bay)
    pub fn sort(&mut self, parcels: &[Parcel]) -> BTreeMap<String, Vec<String>>
}
```

`sort` returns each bay's parcel ids, in the order they came off the belt. A bay with no parcels isn't in the map, and a parcel that's set aside isn't in it at all. The rules:

- A postcode's area is the letters it starts with, in capitals: `ls6 1aa` is in `LS`. If the postcode doesn't start with a letter, the parcel is set aside.
- If no route serves the area, the parcel is set aside.
- A parcel one person can lift, from 1 g up to and including 20 kg (20,000 g), goes to its area's bay. One over 20 kg, up to and including 30 kg, goes to the heavy bay, `HV`, whatever its area. One that weighs 0 g was never weighed, and one over 30 kg is more than the depot takes: both are set aside.

```rust
let mut sorter = Sorter::new(&[("LS", "A3"), ("HG", "C1")]);
sorter.sort(&[
    Parcel::new("P1", "LS6 1AA", 900, "..."),
    Parcel::new("P2", "HG1 2BB", 25_000, "..."),
    Parcel::new("P3", "ZE1 0AA", 900, "..."),
])
// {"A3": ["P1"], "HV": ["P2"]}: P3 is set aside, as nothing serves ZE
```

That's what it should do. It loses parcels it shouldn't, and it doesn't say which or why.

**The `log` crate** is how most Rust libraries say what they're doing. It's a *facade*: the library calls its macros, and the program that uses the library chooses a *logger*, from another crate, that decides where the lines go and which ones to keep. A library never chooses the logger. Until a program installs one, every line is thrown away. The most detailed level `log` lets through, `log::max_level()`, starts at `Off`, so until then the macros don't even work out their arguments. There's one macro for each *level*, from most to least serious: `error!`, `warn!`, `info!`, `debug!` and `trace!`. Each takes a format string, as `println!` does. Here it is in a library's lending desk:

```rust
use log::{debug, warn};

pub fn lend(book: &Book, card: &Card) -> bool {
    if card.expired {
        warn!("card {} has expired, so {} stays on the shelf", card.number, book.title);
        return false;
    }
    debug!("{} lent on card {}", book.title, card.number);
    true
}
```

Every line also has a *target*, which by default is the module it was logged from, such as `l7_parcel_sorter`. `Sorter::new` already logs one line, with `info!`.

Make the sorter say what it decides:

- One **`warn!`** line for each parcel it sets aside, with the parcel's id in the message. A parcel that goes in a bay gets no warn line.
- A **`debug!`** line for each parcel it puts in a bay, with the parcel's id and the bay's name in the message.
- Lines about other decisions along the way are up to you, at `debug`.

The tests read what the sorter logs, not what it prints, so `println!` won't do. A helper in `tests/common/mod.rs`, `capture_log(level, work)`, runs `work` and hands back every line logged on the test's own thread while it ran, at `level` or more serious, as a `Line` with its `level`, `target` and `message`. `log` has one logger for the whole test program, and the tests run side by side on several threads, so the helper's logger keeps each line for the thread that logged it, and each test sees its own lines and no other test's. The core tests catch everything at `debug` and above.

Run the tests on the starter and five of the six fail, each ending "the sorter logged:" and then "(nothing)". Add the log lines, and run them again. If a parcel that should be in a bay still isn't, its test prints every line your sorter logged about it: read them, find the decision that lost it, and fix that. The tests are right; the sorter is wrong.

<!-- stage: stretch1 -->
The depot manager runs the sorter all day with the log at `info`, and keeps it on a screen. When something goes wrong, an engineer turns it up to `debug`. Make the log right for both of them:

- At `info`, each call to `sort` logs **one** info line, the batch's summary, and it reads exactly like this, with the three numbers for the batch:

  ```text
  sorted 4 parcels: 2 in bays, 2 set aside
  ```

  The warn lines for parcels set aside still show, since someone has to go and get them. Nothing else shows at `info`.
- **No line, at any level, has a customer's address in it.** A log is read by far more people, and kept for far longer, than anything else the sorter touches.
- The sorter keeps a running count of the parcels each bay has had, and `load_report` writes it out:

  ```rust
  pub fn load_report(&self) -> String      // "A3 2, C1 1, HV 1": each bay in bay order
  pub fn reports_built(&self) -> usize     // how many times load_report has been called
  ```

  At the end of every `sort` the starter writes the report to standard output with `println!`. Put it in the log instead, as one `debug` line with the report in it, such as `loads: A3 2, C1 1, HV 1`. On a busy day the report walks hundreds of bays, which is why the sorter counts every report it builds, and the report must **not be built at all when nobody is reading `debug`**. The tests check that with `reports_built`.

The tests catch lines at different levels: `info` for the summary, `trace` to look for addresses in everything, and `debug` for the report. Run them on your core solution and four of the five fail, or all five if one of your lines already has an address in it.

What the macros already do for you is exact. Before a `log` macro works out its arguments, it compares its level with two limits, and if either says no, the arguments are never evaluated:

- `log::STATIC_MAX_LEVEL`, fixed when the program is compiled. It's `Trace` unless one of `log`'s `max_level_*` features is on, or, in a build without debug assertions, such as `--release`, one of its `release_max_level_*` features. Lines above it are compiled out of the program.
- `log::max_level()`, which the program sets at run time with `log::set_max_level`; a logger's setup usually does it. It's `Off` until something sets it.

So with the log at `info`, `debug!("{}", slow())` doesn't call `slow()`, as long as the program's maximum is `Info`. But a logger can be choosier than `max_level()`: it might keep `debug` lines from one module and only `info` from the rest, and then `max_level()` has to be `Debug` so that module's lines get through. Every other module's `debug!` then works out its arguments, hands the logger a line, and the logger throws it away. The tests' logger is like that: some tests in the program catch `trace`, so `max_level()` is `Trace` for all of them, and each test's catcher keeps only its own level. To ask the logger itself whether a line would be kept, before doing any work for it, there's `log_enabled!`:

```rust
use log::{debug, log_enabled, Level};

if log_enabled!(Level::Debug) {
    let overdue = overdue_books(&loans);        // slow: reads every loan
    debug!("{} books overdue: {}", overdue.len(), overdue.join(", "));
}
```

`log_enabled!` checks the same two limits and then asks the logger's `enabled`, for this module's target.

<!-- stage: stretch2 -->
At `debug` the log is busy, and two engineers chasing two parcels have to pick out each one's lines by its id. `tracing` gives each parcel a *span*: a stretch of the program's work with a name and fields of its own, which every line logged while it's open belongs to. Add the crate, with its `log` feature, which is explained below:

```text
cargo add tracing --features log
```

Until you do, the stage's tests stop with **E0432** "unresolved import `tracing`" and **E0433** "cannot find module or crate `tracing` in this scope", labelled "use of unresolved module or unlinked crate `tracing`", in `tests/stretch2.rs` and `tests/spans/mod.rs`.

`tracing` has `error!`, `warn!`, `info!`, `debug!` and `trace!` too, and they take the same format strings as `log`'s, so `use tracing::{debug, info, warn};` in place of `log`'s gives you its *events* with no other change. They can also carry fields: `warn!(grams = weight, "too heavy")`, with `%` before a value to record it with `Display`, and `?` for `Debug`. A span is made with a macro and entered with a guard, as with a lock, or for a whole function with the `#[instrument]` attribute. Both, on something that isn't a sorter:

```rust
use tracing::{debug, debug_span, field, instrument, Span};

fn reshelve(book: &Book) {
    let span = debug_span!("book", isbn = %book.isbn, shelf = field::Empty);
    let _inside = span.enter();               // inside the span until _inside is dropped
    let shelf = shelf_for(book);
    span.record("shelf", shelf.as_str());     // shelf was left empty above; now it's known
    debug!("{} goes on {shelf}", book.title);
}

#[instrument(level = "debug", skip(desk), fields(due = field::Empty))]
fn renew(desk: &mut Desk, book: &Book) {      // a span called renew, with fields book and due
    let due = desk.renew(book);
    Span::current().record("due", due.as_str());   // the span the code is in now: renew's
    debug!("{} renewed until {due}", book.title);
}
```

`#[instrument]` makes a span named after the function, unless you give it `name = "..."`, and enters it for each call. Left to itself, it's at `info`, and it records **every argument** of the function as a field: numbers and strings as they are, anything else with its `Debug`. In `renew`, `book` is recorded whole, as `Book { title: ..., isbn: ... }`. `skip(...)` leaves named arguments out, `skip_all` leaves them all out, and `fields(...)` adds fields of your own. A method's `self` counts as an argument, so `#[instrument]` on a method of `Sorter` gives **E0277** "`Sorter` doesn't implement `std::fmt::Debug`" until `self` is skipped.

What the tests look for:

- One span for each parcel, called **`parcel`**, at **`debug`**, in the order the parcels came off the belt.
- A field **`id`** on it, holding the parcel's id as text: record it with `%`, or as a `&str`. With `?` it would be the `Debug` of a `String`, quotes and all.
- A field **`bay`**, recorded with the parcel's bay once the sorter knows it, and left empty for a parcel that's set aside.
- Every event about a parcel happens inside that parcel's span, and in no other parcel's. The batch summary, which is about all of them, is outside every parcel span.
- No field of any span or event has a customer's address in it.

`tests/spans/mod.rs` has the stage's helper, `capture_trace(work)`. It runs `work` with a collector made for that one call, made the default for the test's own thread with `tracing::subscriber::with_default`, and hands back a `Trace` with every span and event in the order they happened: their levels, their fields as text and which span each one was inside. Tests running side by side never see each other's spans.

Core's and stretch 1's tests still read `log`, and must keep passing. That's what the `log` feature is for: as long as no `tracing` subscriber has ever been set in the program, every event is sent to `log` as well, at the same level and with the same target. Its message is the event's message, followed by any other fields as `name=value`. A span with fields sends a line too, at the span's own level, such as `parcel; id=P1`, which is one more reason for the span to be at `debug`, where stretch 1's count of `info` lines doesn't see it. Entering and leaving a span send lines of their own, at `trace` and with the target `tracing::span::active`. But a `log` line has only the event's own fields, never its span's, so **keep the parcel's id in each event's message**, as core asked: a program that reads the log through `log` can't see the span.

Leave stretch 1's `log_enabled!` as it is. `tracing` has an `enabled!` macro, but it asks the `tracing` subscriber, and with no subscriber set it says no, even when a `log` logger would keep the line; stretch 1's test for the load report would fail. With a subscriber set and no `log` logger, as in this stage's tests, `log_enabled!` says no, so the load report isn't in their trace, and they don't look for it.

<!-- stage: stretch3 -->
The vans are loaded straight from the bays. The code is in `src/stretch3.rs`, which isn't part of the library yet. Add this line to `src/lib.rs`:

```rust
pub mod stretch3;
```

Until you do, the tests stop with **E0432** "unresolved import `l7_parcel_sorter::stretch3`", labelled "could not find `stretch3` in `l7_parcel_sorter`". With the line in, it compiles. It adds:

```rust
pub struct Van {
    pub bay: String,
    pub shelves: BTreeMap<char, Vec<String>>,   // parcel ids on each shelf, 'A' to 'D'
    pub manifest: Vec<String>,                  // one line for each stop
}

pub fn load_vans(bays: &BTreeMap<String, Vec<String>>) -> Vec<Van>
```

`load_vans` takes bays as `sort` returns them, and loads one van for each bay, in bay order. A van's round delivers the bay's parcels in the order they came off the belt, and a van has four shelves, A to D. The round is shared out over the shelves in delivery order, a quarter to each: with `n` stops, the stop at position `k`, counting from 0, goes on shelf `k × 4 / n`, rounded down, where shelf 0 is A. Eight stops go two to a shelf; six go A, A, B, C, C, D; one goes on A. The manifest has a line for each stop, numbered from 1, as drivers count: `stop 1: P1, shelf A`.

Every test fails with the same panic. For the shortest one it reads:

```text
thread 'a_round_of_one_goes_on_shelf_a' (...) panicked at src/stretch3.rs:94:5:
index out of bounds: the len is 4 but the index is 4
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

The number in brackets is the thread's id, and changes from run to run. The line the panic names is where the bad value was *used*. Your job is to find where it was *made*.

Three tools, each of which you'll need:

- **A backtrace.** Run one failing test with the environment variable set, for that one command: `RUST_BACKTRACE=1 cargo test --test stretch3 a_round_of_one_goes_on_shelf_a` (in PowerShell, set `$env:RUST_BACKTRACE=1` first). Below the panic, a `stack backtrace:` lists the calls that were under way when it happened, innermost first, each with the file and line it had reached. The first few frames are the panic's own machinery, such as `core::panicking::panic_bounds_check`; then come your crate's functions, named by their path, such as `l7_parcel_sorter::stretch3::...`; then the test function and the test harness's frames, which end at a `call_once`. With `1` you get a short form that stops there; `RUST_BACKTRACE=full` shows every frame, the test harness's threads included, with addresses. Which frames appear, and how they're written, differ from one platform and Rust version to another, but your own functions are always there in a debug build.
- **`dbg!`**, from Weather station. Wrap any expression in it and the program goes on with the expression's value, while `dbg!` writes the file, line, expression and value, `Debug`-formatted, to standard error: `let round = dbg!(plan(stops));`. The test harness keeps a test's output to itself unless the test fails, and this one does, so it shows.
- **`#[track_caller]`**. A backtrace tells you which function called the one that panicked; this attribute puts the caller in the panic message itself. When a function marked with it panics, the location in the message is the line that *called* the function, not the line inside it. It's how `unwrap` and `expect` report the line in your code rather than one in the standard library. On a lookup that isn't the exercise:

  ```rust
  #[track_caller]
  fn day_name(day: usize) -> &'static str {
      ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][day]   // a panic here names the caller's line
  }
  ```

  The backtrace still shows the function's own frame.

Then three things to do:

1. Find **the function whose code works out the bad value**. It may not be in the backtrace at all. Write its name in a file called `ANSWER.txt` in the challenge folder, next to `Cargo.toml`: just the name, with no parentheses and no path, as you'd write `area_of` for the function in `src/lib.rs`. A check compares the file with the answer, ignoring case and spaces around it.
2. Fix the bug there, so the tests pass.
3. Put `#[track_caller]` on the function the panic happened in. A mistake that makes it panic is always its caller's, so that's the line its panic should name. A check reads `src/stretch3.rs` to make sure **`#[track_caller]` is in it**. Before you add it, look at what the panic says; afterwards, put the bug back for a moment and look again.

Take your `dbg!` calls out once you're done.
