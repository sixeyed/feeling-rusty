<!-- stage: core -->
The starter knew why it set each parcel aside, and threw the reason away:

```rust
let Ok(bay) = self.bay_for(parcel) else {
    continue;
};
```

A `let ... else` can't look inside the `Err`, so the `SetAside` that `bay_for` worked out was dropped on the spot. A `match` keeps it, and that's where the warn line goes:

```rust
use log::{debug, info, warn};

for parcel in parcels {
    let bay = match self.bay_for(parcel) {
        Ok(bay) => bay,
        Err(reason) => {
            warn!("{} set aside: {reason}", parcel.id);
            continue;
        }
    };
    debug!("{} goes to bay {bay}", parcel.id);
    *self.loads.entry(bay.clone()).or_default() += 1;
    bays.entry(bay).or_default().push(parcel.id.clone());
}
```

Run the tests with those lines in, and the one that still fails prints what the sorter said about P1025:

```text
WARN P1025 set aside: 20000 g is over the depot's limit of 30000 g
```

20 kg isn't over 30 kg, so the reason itself is wrong, and only one function gives that reason:

```rust
fn handling(weight_grams: u32) -> Result<Handling, SetAside> {
    match weight_grams {
        0 => Err(SetAside::NotWeighed),
        grams if grams <= ONE_PERSON_LIMIT => Ok(Handling::OnePerson),
        TWO_PERSON_FROM..=DEPOT_LIMIT => Ok(Handling::TwoPerson),
        grams => Err(SetAside::TooHeavy { grams }),
    }
}
```

The starter's guard said `grams < ONE_PERSON_LIMIT`, and the two-person arm starts at 20,001, so a parcel of exactly 20 kg matched neither and fell into the last arm, which catches everything left over and calls it too heavy. A catch-all arm is only as right as the arms above it. Had the first arm been the range pattern `1..ONE_PERSON_LIMIT`, rustc's `non_contiguous_range_endpoints` lint would have warned "multiple ranges are one apart"; a guard is just an expression, and no lint reads it. `1..=ONE_PERSON_LIMIT` is the other good fix.

`warn` is for something a person has to act on: someone has to go and fetch that parcel. Every parcel that goes in a bay is a routine decision, which is `debug`. The solution also logs a `debug` line in `bay_for`, once the area, bay and handling are known, so a parcel's lines show how far it got before something went wrong. A program reading this library's log installs a logger of its choice, such as `env_logger`, which picks levels from the `RUST_LOG` environment variable; the library never needs to know which.

<!-- stage: stretch1 -->
The summary needs a count kept while the loop runs, and the report moves from standard output to the log:

```rust
use log::{debug, info, log_enabled, warn, Level};

let mut set_aside = 0;
for parcel in parcels {
    // ... as in core, with `set_aside += 1;` before the `continue`
}
info!(
    "sorted {} parcels: {} in bays, {} set aside",
    parcels.len(),
    parcels.len() - set_aside,
    set_aside
);
if log_enabled!(Level::Debug) {
    debug!("loads: {}", self.load_report());
}
```

Each level has a reader. `info` is the manager watching the run: one line per batch. `warn` is the same manager, told to do something. `debug` is the engineer working out why: every decision, and the report. `error` would be for the sorter itself failing, and `trace` for step-by-step detail nobody wants by default.

The tempting version is `debug!("loads: {}", self.load_report())` on its own. The macro compares `Debug` with `log::STATIC_MAX_LEVEL` and `log::max_level()` before it works out its arguments, so in a program whose maximum is `Info`, `load_report` isn't called. But `max_level()` is one level for the whole program, and the logger may be choosier than that, per module. Then `load_report` runs, and the logger throws the line away. The tests' logger works that way, and `reports_built` catches the waste. `log_enabled!` asks the logger, for this module's target, before any work. It also earns its place when the work for a line takes several statements, which no macro argument could hold back.

The address belongs to the driver. `Parcel` derives `Debug`, so `{:?}` on a parcel writes `address: "..."` into every line it's in, and logs are kept for months, copied to other systems and read by people who never needed it. The id is enough to tell parcels apart. A line at `trace` is no safer than one at `warn`: the test looks at every level, because someone will turn `trace` on.

<!-- stage: stretch2 -->
The loop's body becomes a method about one parcel, and the span goes on it:

```rust
use log::{log_enabled, Level};
use tracing::{debug, info, warn};

#[tracing::instrument(
    name = "parcel",
    level = "debug",
    skip_all,
    fields(id = %parcel.id, bay = tracing::field::Empty)
)]
fn place(&mut self, parcel: &Parcel) -> Option<String> {
    match self.bay_for(parcel) {
        Ok(bay) => {
            tracing::Span::current().record("bay", bay.as_str());
            debug!("{} goes to bay {bay}", parcel.id);
            *self.loads.entry(bay.clone()).or_default() += 1;
            Some(bay)
        }
        Err(reason) => {
            warn!("{} set aside: {reason}", parcel.id);
            None
        }
    }
}
```

`sort`'s loop pushes each `Some(bay)` and counts each `None`. `bay_for`'s debug line is inside the span too, since `bay_for` is called from inside `place`.

`skip_all` is the important part. Without it, `#[instrument]` records every argument: `self` doesn't build, as `Sorter` has no `Debug`, and with only `skip(self)`, `parcel` is recorded with its `Debug`, address and all. Both stretch 1's and this stage's tests catch that, stretch 1's through the `log` feature, which turns the span into a `log` line `parcel; parcel=Parcel { ..., address: "..." } id=P2021`. `fields` then names exactly what the span carries.

`level = "debug"` keeps the span with the lines about one parcel; left at `info`, the same feature would put a `parcel; id=...` line beside the manager's summary. `bay` is declared `Empty` because nothing knows it when the span opens. Recording it on the span, rather than only in a message, means a subscriber can file every line inside it under that bay. `debug_span!` with `enter` works just as well, with `span.record` on the variable.

The id stays in each event's message. `tracing`'s own subscribers can show an event's spans beside it, as `tracing-subscriber`'s `fmt` does, but a program that reads this library through `log` only gets the event's own fields.

A program sets a subscriber once, for every thread, with `tracing::subscriber::set_global_default`. The tests use `with_default`, which sets it for one thread for the length of a closure, so each test has its own.

<!-- stage: stretch3 -->
The backtrace, with `RUST_BACKTRACE=1`, on macOS with rustc 1.100, starts like this after the panic's own frames:

```text
   3: l7_parcel_sorter::stretch3::shelf_label
             at ./src/stretch3.rs:94:5
   4: l7_parcel_sorter::stretch3::load_van
             at ./src/stretch3.rs:74:20
   5: l7_parcel_sorter::stretch3::load_vans
             at ./src/stretch3.rs:39:19
   6: stretch3::a_round_of_one_goes_on_shelf_a
```

`shelf_label` has two callers, and frame 4 says it was `load_van`, which only passes on `stop.shelf`. The stops come from `plan_round`, which has already returned, so no backtrace can show it. `dbg!` can:

```text
[src/stretch3.rs:38:21] plan_round(parcels) = [
    Stop {
        parcel: "P9",
        number: 1,
        shelf: 4,
    },
]
```

The shelf is wrong the moment the stop is made. `plan_round` hands `stop_for` the position from `enumerate`, counting from 0, as `stop_for`'s doc comment says it should. `stop_for` then worked out the shelf from the stop's number, which counts from 1, so the last stop of every round got `n × 4 / n`, which is 4, and every other stop moved up. The answer is `stop_for`, and the fix is there:

```rust
fn stop_for(parcel: &str, index: usize, stops: usize) -> Stop {
    Stop {
        parcel: parcel.to_string(),
        number: index + 1,
        shelf: index * SHELVES / stops,
    }
}
```

Making `shelf_label` return `'D'` for anything past the end would stop the panic and still put stops on the wrong shelves; the five-stop manifest test catches that.

```rust
#[track_caller]
fn shelf_label(shelf: usize) -> char {
    SHELF_LABELS[shelf]
}
```

With the attribute, the same bug panics "at src/stretch3.rs:74:20", the call in `load_van`, while the backtrace still lists `shelf_label`'s frame. That's the right place for it: a lookup that panics on a bad argument is reporting its caller's mistake, the way `unwrap` does.

`dbg!` is for a session like this one; Weather station's `clippy::dbg_macro` lint keeps it from staying. For a longer hunt, a debugger such as `lldb` or `gdb`, installed separately, can stop at the panic and show every frame's variables; the Rust toolchain comes with wrappers, `rust-lldb` and `rust-gdb`, that teach them Rust's types.
