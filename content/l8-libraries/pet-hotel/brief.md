Tailwind Lodge is a hotel for dogs, cats and rabbits, and its front desk prices stays, checks guests in and watches the kennel heating through a small Rust library. The lodge's own team has just taken the library over from the agency that wrote it. It works, and its tests pass, but the agency's lint settings are scattered through `src/lib.rs`, a few habits slipped past review, and it's still on the 2021 edition. Over four stages you'll set the house rules in one place, choose which of clippy's extra lints the lodge wants, and move the crate to Rust 2024, without changing what it does.

<!-- stage: core -->
Open `src/lib.rs`. At the top are three crate-wide lint attributes:

```rust
#![deny(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::missing_errors_doc, clippy::missing_panics_doc)]
```

and further down, `nightly_rate` and `check_in` each carry `#[allow(clippy::manual_range_contains)]`. The agency writes a range check as two comparisons, `kg >= 10 && kg <= 25`, rather than clippy's preferred `(10..=25).contains(&kg)`, and the lodge's team is happy to keep that style everywhere.

Settings like these belong in `Cargo.toml`, in a `[lints]` table. Cargo hands each entry to the compiler and to clippy for every build, so a reader finds the rules in one place, and they apply to *every* target in the package: the library, the files in `tests/`, and `examples/front_desk.rs`, which an attribute in `lib.rs` never reaches. Here is the shape, for a different crate:

```toml
[lints.rust]
unused_qualifications = "warn"

[lints.clippy]
needless_return = "allow"
enum_glob_use = { level = "deny", priority = 0 }
```

A lint goes under the table named for the tool before its `::`: rustc's own lints, with no prefix, under `[lints.rust]`; clippy's under `[lints.clippy]`, without the `clippy::`. (There's a `[lints.rustdoc]` table for rustdoc's lints too.) An entry is the level as a string, or a table with a `level` and a `priority`, which stretch 1 needs.

The four levels:

- `allow`: the lint is off.
- `warn`: a finding is printed as a warning, and the build carries on.
- `deny`: a finding is an error, and the build stops.
- `forbid`: like `deny`, and nothing lower down can change it. An `#[allow]` on an item underneath is itself an error.

This challenge's `clippy` check runs `cargo clippy --all-targets -- -D warnings`. The `-D warnings` turns every warning into an error, so under the check `warn` and `deny` both fail the stage; the difference shows in everyday `cargo build` and `cargo test`, where `warn` lets you carry on. `-D warnings` doesn't wake a lint that's at `allow`: an allowed lint never produces a warning to turn into an error.

Move the crate-wide attributes into a `[lints]` table in `Cargo.toml`, each lint at the level its attribute set, and take them out of `lib.rs`. The two `#[allow(clippy::manual_range_contains)]` lines are the same rule written twice, so make it one crate-wide `allow` in the table and delete both.

One attribute stays where it is: `#[allow(unsafe_code)]` on `temperature_alarm`. The heating code calls `abs` from the C library, which needs an `unsafe` block, and that's the crate's single exception to the `deny`, so it belongs on that one function. It's also why the rule is `deny`, not `forbid`. Many crates do write `unsafe_code = "forbid"`, the strongest promise a crate can make, but it can't have exceptions. Try it, and the build stops with two errors. **E0453** "allow(unsafe_code) incompatible with previous forbid", "overruled by previous forbid", points at the `#[allow]`, with the note "`forbid` lint level was set on command line (`-F unsafe_code`)"; and since the `#[allow]` no longer counts, the `unsafe` block itself is reported: "usage of an `unsafe` block", with the note "requested on the command line with `-F unsafe-code`". Cargo passes the table to the compiler as command-line flags, which is what those notes mean.

The tests already pass and must keep passing. The stage is held by four checks:

- the tests;
- clippy: leave out the `manual_range_contains` entry and clippy reports "manual `RangeInclusive::contains` implementation" in `nightly_rate` and "manual `!RangeInclusive::contains` implementation" in `check_in`;
- `Cargo.toml` has a `[lints` table naming `unsafe_code`, `missing_docs`, `missing_errors_doc`, `missing_panics_doc` and `manual_range_contains`, and the word `deny`;
- `src/lib.rs` has no `#![deny(`, `#![warn(`, `#![allow(` or `#![forbid(` left, and doesn't mention `manual_range_contains`.

The `Cargo.toml` check reads text, so any spelling of the table works, but it can't tell which level goes with which lint: keeping each lint at its old level is up to you. Since `missing_docs` now reaches the tests and the example too, each of those files starts with a `//!` line; a file of your own in `tests/` without one would fail clippy with "missing documentation for the crate".

<!-- stage: stretch1 -->
Clippy sorts its lints into groups. The ones on by default are `correctness`, `suspicious`, `style`, `complexity` and `perf`. Off by default are `pedantic` (stricter, with the odd false alarm, and well worth a look), `nursery` (still being worked on), `cargo` (about the manifest) and `restriction`, which is stretch 2's. The house wants `pedantic` on.

A group goes in `[lints.clippy]` like a lint, and a single lint can override the group it belongs to. Cargo doesn't promise any order for the entries in a table, so the `priority` says which comes first: lower numbers are applied first and higher numbers override them, and an entry without one has priority 0. A group with a priority below 0 is the background, and the single lints at 0 are the exceptions laid over it:

```toml
[lints.clippy]
nursery = { level = "warn", priority = -1 }
missing_const_for_fn = "allow"
```

Put a group at the same priority as a lint and clippy stops the build: "lint group `pedantic` has the same priority (0) as a lint", with the note "the order of the lints in the table is ignored by Cargo". That's the lint `clippy::lint_groups_priority`, on by default.

Turn on `pedantic` at `warn`, with `must_use_candidate = "allow"` laid over it. `must_use_candidate` says "this function could have a `#[must_use]` attribute" about every public function that returns a value: you saw in Coffee cart that `#[must_use]` is worth it where dropping the result is a likely bug, and the lodge's team would rather choose those places than mark every getter.

Clippy then finds four things in the library:

- "item in documentation is missing backticks" (`doc_markdown`), in the docs on `stay_cost`;
- "casts from `u8` to `u32` can be expressed infallibly using `From`" (`cast_lossless`), in `stay_cost`;
- "variables can be used directly in the `format!` string" (`uninlined_format_args`), in `gen`;
- "more than 3 bools in a struct" (`struct_excessive_bools`), on `Guest`.

Fix the first three. The fourth is a deliberate exception: the four `bool`s are the booking form's four separate yes-or-no questions, and turning them into something else would change the crate's API for no gain. Clippy's help line suggests `#[allow(clippy::struct_excessive_bools)]`, but the house marks exceptions with `#[expect]`, which you met in Coffee cart's tests, and a `reason`:

```rust
#[expect(clippy::needless_range_loop, reason = "the index is also the seat number")]
fn print_seats(seats: &[Seat]) { /* ... */ }
```

Every lint attribute takes a `reason`, which is printed with the lint's message. `#[expect]` turns the lint on for that item and keeps its finding quiet; if the finding ever goes away, because someone changed the code, you get the warning "this lint expectation is unfulfilled" instead, so a stale exception doesn't sit there for ever. `#[allow]` would stay silent.

The same goes for the exception you left in core: make the `#[allow(unsafe_code)]` on `temperature_alarm` an `#[expect]` with a reason.

The stage is held by four checks:

- the tests;
- clippy;
- `Cargo.toml` mentions `pedantic` and `priority`, and doesn't name `doc_markdown`, `cast_lossless`, `uninlined_format_args` or `struct_excessive_bools`, so the findings are dealt with in the code rather than switched off in the table. The check reads the file as text and a `#` comment counts, so don't name those four in a comment there either;
- `src/lib.rs` names `struct_excessive_bools`, has an `expect(` and a `reason`, has no `allow(` at all, and doesn't name `doc_markdown`, `cast_lossless` or `uninlined_format_args`, so one `#![expect(...)]` at the top of the crate naming all four lints doesn't stand in for fixing the first three.

These are text checks, so they can't do everything. An `#[expect]` is met whenever the code beneath it would trip the lint, whatever level the table sets, so it can't show that `pedantic` is on: the `Cargo.toml` check stands in for that, and getting the priority right is what keeps clippy happy. That check reads text too, so it can't tell `pedantic = "allow"` from `"warn"`: the group only does its job at `warn`. And `reason` is looked for once in the file, so it can't tell whether *each* `#[expect]` has one: give both a reason.

<!-- stage: stretch2 -->
The `restriction` group is different. Its lints forbid things that are fine in most code and wrong in some: `as` casts, indexing with `[]`, arithmetic that could overflow. Some of them contradict other lints: `implicit_return` wants a `return` at the end of every function, which the `style` group's `needless_return` asks you to leave out. It's a shelf to choose from one lint at a time, and clippy says so if you turn the group on: "`clippy::restriction` is not meant to be enabled as a group", from `clippy::blanket_clippy_restriction_lints`, along with a few dozen findings.

The lodge picks three:

- `unwrap_used`: an `unwrap()` is a panic waiting for its day. "used `unwrap()` on an `Option` value".
- `dbg_macro`: `dbg!` is for a debugging session, not for the lodge's till. "the `dbg!` macro is intended as a debugging tool".
- `print_stdout`: a library that prints writes on its callers' terminal whether they want it or not. "use of `println!`".

Add all three to `[lints.clippy]`, at `warn`, then change the library's code so they find nothing:

- `nightly_rate` ends in `dbg!(rate)`. With the macro gone, clippy points out the `let` that only exists to be returned: "returning the result of a `let` binding from a block".
- `check_in` prints a line for each guest. The caller has the reference it returns, and can print it if it wants to.
- `gen` unwraps the first letter of the name. It can't panic, since `check_in` refuses an empty name first, but nothing in the code says so. Clippy's help suggests `expect()` with a message, which would quiet the lint and keep the panic; the better change is the one where the check and the letter are the same step, and `gen` is handed something that can't be missing.

The table reaches `examples/front_desk.rs` as well, and clippy will report its `println!` calls. Printing is what an example is for, so there an exception is right: an `#![expect(...)]` with a reason at the top of the file, after its `//!` lines, covers the whole example. The checks only read `src/lib.rs`, so they can't tell an `#![expect]` there from an `#![allow]`; the house rule is still `expect`.

The lints reach `tests/` too, `unwrap_used` included, which is why the tests compare whole `Result`s with `assert_eq!` rather than unwrapping them.

The stage is held by four checks:

- the tests;
- clippy;
- `Cargo.toml` names `unwrap_used`, `dbg_macro` and `print_stdout`. Like core's check, it reads text, so it can't tell `"warn"` from `"allow"`: the lints are only doing their job at `warn`;
- `src/lib.rs` has no `.unwrap()` or `.expect(`, no `dbg!`, no `print!`, `println!`, `eprint!` or `eprintln!`, and doesn't name the three lints. So the library's findings are fixed rather than marked, swapping `unwrap()` for `expect()` doesn't count as a fix, and neither does moving the message to standard error, which is still the caller's terminal. (`#[expect(...)]` attributes are fine: the check looks for `.expect(`, a method call.)

<!-- stage: stretch3 -->
An *edition* is a set of language changes that a crate opts into with one line in `Cargo.toml`. Editions come every three years (2015, 2018, 2021 and 2024), and crates on different editions link together freely, so a library can move without its callers moving. Each edition can take back something the last one allowed, which is why a crate has to ask.

Change `edition = "2021"` to `edition = "2024"`. Three things in this crate stop compiling:

- **`gen` is a keyword.** Rust 2024 reserves it for `gen` blocks, a way of writing iterators that's still to come, so the private function `gen` is now "expected identifier, found reserved keyword `gen`", and its call is "expected expression, found reserved keyword `gen`". Rename it, or keep the name as a raw identifier, `r#gen`, which the help line suggests.
- **`extern` blocks must be `unsafe`.** "extern blocks must be unsafe". A block of declarations from C is a promise that the signatures match the C library, and Rust can't check it, so 2024 makes the block say `unsafe extern "C"`. Once it does, the house rule notices: the `unsafe_code` lint reports "usage of an `unsafe extern` block", with the note "requested on the command line with `-D unsafe-code`". The block is part of the same exception as the call, so mark it the same way you marked `temperature_alarm` in stretch 1.
- **`std::env::set_var` is unsafe.** The example sets `RUST_BACKTRACE` before it starts, which is now **E0133** "call to unsafe function `std::env::set_var` is unsafe and requires unsafe block". On some platforms, changing the environment while another thread reads it is undefined behaviour, and the standard library can't prevent that, so the caller has to promise it can't happen. You have two choices. One is to wrap the call in an `unsafe` block with a `// SAFETY:` comment saying why it holds here (it's the first line of `main`, before any other thread exists). The house rule then reports the block, "usage of an `unsafe` block", with the note "requested on the command line with `-D unsafe-code`", so it needs an exception too: an `#[expect(unsafe_code, reason = "...")]` on `fn main`, the way `temperature_alarm` carries one, or on the `unsafe { ... }` statement itself, since a lint attribute can go on a statement. The other choice is to delete the line, and let whoever runs the example set the variable in their shell.

The unsafe code here was already in the crate; you're only marking it, so that it's visible to readers and to the lint. Leave `abs` and its call as they are, apart from the attribute: this stage is about the edition, not about how the alarm works.

Rust has a tool for this move. `cargo fix --edition`, run while the crate is still on 2021, makes the changes the new edition needs and leaves the line in `Cargo.toml` for you. Running it is your choice, and the walkthrough shows what it did here. Read what it changes before you keep it: it doesn't know about the house rules. Your workspace is a git repository, and by now it has changes you haven't committed, so cargo fix refuses to start: "the working directory of this package has uncommitted changes, and `cargo fix` can potentially perform destructive changes; if you'd like to suppress this error pass `--allow-dirty`, or commit the changes to these files". Commit first, or add `--allow-dirty` if you're happy to compare by eye.

On the 2024 edition `cargo fmt` follows the 2024 style too, which sorts imports differently: in a `use` list, names starting with a capital now come first. The files you were given are laid out so they're already tidy either way.

The stage is held by four checks: the tests; clippy, which builds the example as well as the tests; `Cargo.toml` says `2024`; and `src/lib.rs` has an `unsafe extern` block and still no `allow(`. The `Cargo.toml` check reads text, as stretch 1's does, so it can't tell `edition = "2024"` from a comment that says 2024; and `unsafe extern`, `r#gen` and an `unsafe` block round `set_var` are all fine on 2021 too, so the edition line itself is yours to get right. As in stretch 1, `reason` can't be checked once per attribute, so make sure your new `#[expect]`s each give one, and the checks don't read the example, so an `#[allow]` there would slip past them.
