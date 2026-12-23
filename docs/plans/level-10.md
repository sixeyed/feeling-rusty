# Plan: Level 10, "Advanced Rust"

Status: approved 2026-12-23, with every proposal under "Open questions" accepted as written.

## Goal

Level 10 has 19 planned topics and no challenges. This plan adds eight, in the shape of Levels 2 to 9: one core plus three stretches, 30 to 50 minutes each.

The level covers what a working Rust developer meets less often but has to be able to read and, now and then, write: the sharper corners of the type system, macros of both kinds, conditional compilation, and `unsafe` with the tools that keep it honest.

It is the first level where the stable toolchain is not enough for every topic. Miri and `cargo fuzz` need nightly, and a profiler is a separate program. How far the level goes to meet them is the main decision in this plan (see "Open questions").

## The challenges

| Order | Id | Kind | Topics | Idea |
|---|---|---|---|---|
| 10 | `l10-seating-plan` | write | const generics, const fn, higher-ranked trait bounds | A theatre's seating grid whose size is part of its type. Sizes worked out at compile time, and a function that takes any row-picker closure. |
| 20 | `l10-smoke-alarm` | extend | attributes, cfg, panic hooks and backtraces | A sensor library with optional features, and a crash report it writes when something panics. |
| 30 | `l10-recipe-card` | write | declarative macros, reading macros | Write `macro_rules!` macros for a recipe book, then read ones you didn't write and say what they expand to. |
| 40 | `l10-name-badge` | write | procedural macros | A derive macro in a crate of its own: `#[derive(Badge)]` writes the code that prints a conference badge for any struct. |
| 50 | `l10-coat-check` | write | unsafe basics, raw pointers, safety docs and invariants | A fixed-size ring of pegs built on raw pointers, behind a safe interface, with every `unsafe` block justified in writing. |
| 60 | `l10-leaky-tap` | fix-bug | undefined behaviour, `MaybeUninit`, `static mut`, Miri | Code that passes its tests and is still wrong. Find the undefined behaviour and remove it. |
| 70 | `l10-phrase-book` | extend | FFI strings | Pass strings to C and take them back: `CString`, `CStr`, who owns what, and Rust functions C can call. |
| 80 | `l10-parcel-scanner` | fix-bug | fuzzing, profiling | The capstone: a label parser that falls over on input nobody thought of and is slower than it should be. Find both with tools, not by reading. |

Prerequisites chain in order; Seating plan lists `l9-status-page`.

### Stages

**Seating plan** (write)
- core: `struct Plan<const ROWS: usize, const SEATS: usize>` over `[[Seat; SEATS]; ROWS]`. Two plans of different sizes are different types, and the compiler rejects mixing them.
- stretch1: `const fn`: capacity and price bands worked out at compile time, used in a `const` and in an array length. What a `const fn` may and may not do.
- stretch2: generic code over any `N`: `impl<const N: usize>` for a row, a default for a const parameter, and a compile-time check with `const { assert!(..) }`.
- stretch3: higher-ranked trait bounds: a method taking `F: for<'a> Fn(&'a Row) -> &'a Seat`. The stage starts from the error you get without `for<'a>`.

**Smoke alarm** (extend)
- core: attributes that change what the compiler tells you: `#[must_use]`, `#[deprecated]`, `#[non_exhaustive]`, `#[allow]` and `#[expect]` with a reason. Checked with clippy as well as tests.
- stretch1: `#[cfg(feature = "...")]`: an optional `celsius` feature adds an API. The stage's tests run with the feature on and with it off.
- stretch2: `cfg!`, `#[cfg_attr]`, `#[cfg(test)]` and `#[cfg(debug_assertions)]`, and why code behind a `cfg` that is off is never even type-checked.
- stretch3: `std::panic::set_hook`, `PanicHookInfo`, `Location` and `Backtrace::capture`: write a one-line crash report, then restore the previous hook.

**Recipe card** (write)
- core: a first `macro_rules!`: one pattern, fragment specifiers (`expr`, `ident`, `ty`), and why it is a macro and not a function.
- stretch1: repetition: `$( ... ),*` with a trailing comma, building a `Vec` of ingredients.
- stretch2: several arms, a macro calling itself, hygiene (a local in the macro can't clash with the caller's), and `$crate` so the macro works from another crate.
- stretch3: reading: three macros to read, each with a question about what a call expands to. Checked with `answer` checks, and the brief shows how to see an expansion for yourself.

**Name badge** (write; starter has a `badge-derive` member crate)
- core: a derive macro with `syn` and `quote`: parse a struct, emit an `impl Badge` naming the type.
- stretch1: walk the fields: the badge lists each field's name and value.
- stretch2: a helper attribute, `#[badge(skip)]` and `#[badge(label = "...")]`.
- stretch3: errors a user can act on: deriving on an enum reports a `compile_error!` at the right span, tested with a doc test marked `compile_fail`.

**Coat check** (write)
- core: what `unsafe` allows and what it doesn't: the five things, an `unsafe` block around one raw pointer read, and a `// SAFETY:` comment. The crate denies `clippy::undocumented_unsafe_blocks`.
- stretch1: raw pointers: `*const T` and `*mut T`, `add`, `read` and `write`, and a ring buffer over a boxed slice that never hands out a pointer.
- stretch2: an `unsafe fn` with a `# Safety` section saying what the caller must promise, and a safe wrapper that keeps the promise. Clippy's `missing_safety_doc` is denied.
- stretch3: the invariant: write down what must always be true of the struct, and fix the one safe method in the starter that can break it.

**Leaky tap** (fix-bug)
- core: undefined behaviour is not a crash: a function that reads out of bounds and passes its test anyway. What the compiler is allowed to assume.
- stretch1: `MaybeUninit`: an array filled one slot at a time, where the starter calls `assume_init` too early.
- stretch2: `static mut`: a counter that is a data race. Replace it with an atomic or a `OnceLock`, and see why the 2024 edition rejects references to a `static mut`.
- stretch3: Miri: see "Open questions". The stage is two bugs no ordinary test catches.

**Phrase book** (extend)
- core: `CString::new` and why it can fail; `as_ptr` and the dangling pointer you get from a temporary.
- stretch1: `CStr::from_ptr`, `to_str` and `to_string_lossy`: taking a string from C that may not be UTF-8. The tests call C library functions that are already linked, such as `strlen`, so no C compiler is needed.
- stretch2: `extern "C" fn` with `#[unsafe(no_mangle)]`: Rust functions C could call, which must not panic across the boundary and must check for null.
- stretch3: ownership across the boundary: `CString::into_raw` and `from_raw`, and a `free` function to match every function that hands a string out.

**Parcel scanner** (fix-bug, capstone)
- core: a fuzz target: a function from bytes to nothing that must never panic. The test drives it with a small seeded generator and finds the panic in the starter's parser.
- stretch1: from a crash to a fix: shrink the failing input by hand, add it as a regression test, fix the parser. A `regression` check.
- stretch2: measuring: a counting allocator shows the parser allocates once per field. The test sets a budget and the starter is over it.
- stretch3: a second property, round trip: parse, print, parse again. It finds a bug no crash would.

## Engine and image

- **Member crates** already work (Level 8), and the image already fetches every member's dependencies, so Name badge needs no engine change. `syn`, `quote` and `proc-macro2` join the offline cache.
- **`features` on a test check** already exists. Smoke alarm needs one stage tested twice, with a feature on and off; if one stage can't carry two test checks with different features, that is a small engine change, to confirm in the first task.
- **Miri**: see below.

## Open questions

- **Miri.** It needs a nightly toolchain. Three ways:
  1. *Run it for real.* A new `miri` check kind, a pinned nightly with the Miri component in the image, and a learner running locally installs the same nightly. The check is skipped with instructions when the nightly isn't there, and the stage's ordinary tests still decide a pass. Costs: an engine change, a larger image (to be measured), and a second toolchain to keep pinned.
  2. *Show it.* No engine change. The brief shows Miri's report for each bug and how to run it yourself. Each bug also has a test that catches it by other means.
  3. *Leave Miri to Level 11.*

  Proposed: option 1. Running Miri is the lesson, and a level about `unsafe` that never runs it is teaching half of it. Option 2 is the fallback if the image grows too much.
- **Fuzzing without `cargo fuzz`.** It needs nightly and a C++ toolchain. Proposed: the fuzz target is an ordinary function driven by a seeded generator in a stable test, and the walkthrough shows the same function under `cargo fuzz`. The skill taught is writing targets and properties, which carries over unchanged.
- **Profiling without a profiler.** A sampling profiler can't run inside the checks. Proposed: measure allocations with a counting allocator, which is deterministic, and have the walkthrough cover `samply` and flame graphs for time.
- **FFI without a C compiler.** Proposed: call C library functions that are already linked and test the exported Rust functions from Rust. Building C with the `cc` crate would need a compiler in the image and on every learner's machine.
- **Eight challenges for 19 topics.** Procedural macros and FFI strings get a challenge each because each needs four stages. Seating plan carries three unrelated type-system topics; the alternative is nine challenges.
- **Order.** Type system and macros first, `unsafe` in the second half, tools last. The other defensible order puts `unsafe` first while the learner is fresh.

## Not in this plan

- `unsafe` beyond one struct: writing allocators, collections with their own layout, `Pin` projection, atomics and lock-free code.
- Attribute and function-like procedural macros, beyond a mention in the walkthrough.
- Sanitizers, `loom`, and benchmarking with `criterion`.
- Level 11.

## Done when

- `scripts/check.sh` passes, with `rusty verify` printing `ok` for all eight challenges and no uncovered Level 10 topic.
- Level 10 opens in the app without `--all-levels`.
- The image builds, and every Level 10 solution passes in it with no network.
