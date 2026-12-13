<!-- stage: core -->
The sorter already knows why it sets each parcel aside: `bay_for` returns a reason with every `Err`. Follow one `Err` into `sort`. What happens to the reason there, and who ever hears it?

---

`warn!` and `debug!` from `log` take a format string, as `println!` does, so the parcel's id and the bay go straight into it. A `let ... else` can only throw an `Err` away; a `match` on the `Result` keeps hold of what's inside it. `SetAside` implements `Display`, so `{reason}` reads as a sentence.

---

In `sort`, the warn line goes where a parcel leaves the loop without a bay, and the debug line where it goes into one. A debug line after each decision in `bay_for` shows how far a parcel got. Once the lines are in, the test that still fails prints the reason your sorter gave for the missing parcel: hold that reason up against the brief's rules, and go to the function that produced it.

<!-- stage: stretch1 -->
Picture the manager's screen at `info` after a busy hour. What does she need to see, what would she scroll straight past, and who ever reads the load report?

---

Levels are for readers: `info` for what the run did, `warn` for what a person must act on, `debug` for each decision. Formatting a whole `Parcel` with `{:?}` brings its `address` along. The macros only check `log::max_level()`, which the tests set to `Trace`; `log_enabled!(Level::Debug)` asks the logger itself, before any work is done.

---

The summary goes after the loop in `sort`, which needs a count of parcels set aside kept while the loop runs. The report's line replaces the `println!` at the end of `sort`, behind the check hint 2 names. Then go through every line you log, in `sort` and in `bay_for`, for a whole parcel formatted with `{:?}` or its `address` field.

<!-- stage: stretch2 -->
A span covers a stretch of work about one thing. Which code in the sorter deals with exactly one parcel, from finding its bay to counting it in? If it isn't a function of its own yet, it can be.

---

`#[instrument]` takes `name`, `level`, `skip` or `skip_all`, and `fields`; `debug_span!` and `enter` do the same by hand. A field whose value isn't known yet is declared as `field::Empty` and filled in later with `record`, on the span itself or on `Span::current()`. The `log` feature is what keeps core's and stretch 1's tests seeing your events.

---

The span belongs on a method of `Sorter` that handles one `&Parcel`, which means moving the body of `sort`'s loop into one; the batch summary stays behind in `sort`. Give the span only the fields you choose, since what `#[instrument]` records unasked includes the parcel's `Debug`, and record the bay at the point where the method learns it.

<!-- stage: stretch3 -->
The function that panicked only looks a number up, and the number it was given was already wrong. Where did that number come from? Follow it backwards, one function at a time.

---

The backtrace shows which function called the one that panicked, and which called that. `dbg!` around the value, at the point where one function hands it to the next, shows whether it was already wrong there, without changing what the program does.

---

The backtrace leads into `load_van`, which only uses each stop's shelf. Put `dbg!` on the round as soon as `load_vans` has it. If a stop's shelf is already wrong there, the mistake is in the code that builds the round, which the backtrace can't show you because it has already returned: read it with the brief's rule beside you. `#[track_caller]` goes on the function the panic message names.
