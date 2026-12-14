Greenrow is a garden centre that sells bed kits: the seed, compost and plants for a border, a herb bed or a strip of meadow. Each design comes with a planting plan written for a bed of a few square metres, and the shop's own small library reads a plan, scales it to the size of the customer's bed and writes it back out. It works. Now the online shop and a landscaper's app want to call it too, and they've asked the obvious question: where are the docs? There aren't any, apart from three old examples that no longer compile. Over four stages you'll document the library the way the standard library is documented: a summary on every item, examples that run as tests, the sections and links readers expect, and a front page.

<!-- stage: core -->
The library is all in `src/lib.rs`, and the tests in `tests/` already show it working. This is what a caller can use:

```rust
pub enum Unit { Grams, Litres, Whole }
pub struct Material { pub name: String, pub amount: u32, pub unit: Unit }
pub struct Plan { /* private fields */ }
pub enum ParseError { NoArea, BadLine(usize) }

impl Plan {
    pub fn new(area: u32, materials: Vec<Material>) -> Plan
    pub fn parse(text: &str) -> Result<Plan, ParseError>
    pub fn materials(&self) -> &[Material]
    pub fn scale(&self, area: u32) -> Plan
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()>
}
```

And this is what the shop says it does, which is what your docs need to tell a caller:

- A plan is text. The first line is `Area` and the bed's size in square metres, and each line after it is an amount, then `g` or `l` if it's weighed or measured, then a name: `200 g grass seed`, `40 l compost`, `3 shrubs`. Blank lines are skipped.
- `parse` reads a plan. It returns `ParseError::NoArea` if the text doesn't start with an `Area` line of at least one square metre, and `ParseError::BadLine(n)` for the first line, counting from 1, that has no amount or no name.
- `save` writes a plan to a file in the same format, so `parse` reads it back as the same plan. It returns the `io::Error` if the file can't be written.
- `new` panics if `area` is zero, and so does `scale`.
- `scale` returns a copy for a bed of a different size and leaves the original alone. Every amount changes in proportion to the area. Grams and litres round to the nearest whole number, with a half rounding up (62.5 g becomes 63 g), whole items always round up (nobody plants half a shrub), and nothing that was on the plan goes down to 0.

As in Weather station, back in Level 1, the lint `missing_docs` reports every public item without a doc comment, and the crate itself if it has no `//!` docs. `src/lib.rs` starts with `#![warn(missing_docs)]`, but somebody quietened it with `#[allow(missing_docs)]` on the `impl Plan` block. Take that out. This stage's `clippy` check runs `cargo clippy --all-targets -- -D warnings`, which turns every warning into an error, so you'll see a list like this, one for each undocumented item:

```text
error: missing documentation for the crate
error: missing documentation for an enum
error: missing documentation for a variant
error: missing documentation for a struct
error: missing documentation for a struct field
error: missing documentation for a method
error: missing documentation for an associated function
```

A *method* takes `self`; an *associated function*, like `parse`, doesn't. Write the docs the way the standard library writes them. Open the page for `Vec::with_capacity` or `str::split_once` and you'll see the same shape every time:

1. **A one-line summary**: a sentence saying what the item is or does, ending with a full stop. It's the line rustdoc shows in lists and search results, so it has to make sense on its own. "Returns a copy of the plan for a bed of a different size." is a summary; "Scale." isn't, and neither is the signature again in words.
2. **Detail**, after a blank `///` line: what a caller can't tell from the signature. Units, rounding, what happens at the edges.
3. **`# Examples`**: a heading, then a fenced code block a reader can copy and run, which checks its answer with `assert_eq!` so it shows what comes back.

Here's a finished item, on a library that isn't this one:

```rust
/// Returns the platform a train leaves from, counting from 1.
///
/// A train that hasn't been given a platform yet returns `None`, and the
/// departure board shows it as "wait". A platform never changes once given.
///
/// # Examples
///
/// ```
/// use departures::Board;
///
/// let board = Board::sample();
/// assert_eq!(board.platform("10:15 to Leeds"), Some(4));
/// ```
pub fn platform(&self, train: &str) -> Option<u32>
```

Not every item needs all three. A field or a variant needs only its summary: "Weighed in grams, written `g` on a plan." The crate's `//!` lines go at the very top of `src/lib.rs`, above `#![warn(missing_docs)]`, and say what the crate is for in a line, then a little more.

What this stage needs:

- `#![warn(missing_docs)]` stays on, and nothing turns it off: no `allow` or `expect` of `missing_docs`, and no `#[doc(hidden)]`, which hides an item from the docs and from the lint. You may make it `deny` instead of `warn`.
- Every doc comment, `///` or `//!`, starts with a summary sentence of at least three words that ends with a full stop, all on its first line.
- `Plan::scale` has an `# Examples` section with an example that checks its answer with `assert_eq!` or `assert!`.

Some of the tests read `src/` as text, to look for what no compiler check can see, such as how a doc comment starts. They can't tell a good sentence from a bad one, so the quality of your prose is up to you.

Three items, `Plan`, `Plan::new` and `Plan::save`, already have doc comments: the old examples, with nothing above them. Give each one a summary and leave the examples as they are for now; they're stretch 1. Examples are compiled only by `cargo test --doc` (or plain `cargo test`), not by clippy, so they don't stop this stage passing. Your own example on `scale` isn't run until stretch 1 either, but write it to work: stretch 1 will run it.

`cargo doc --open` shows your docs as a web page, laid out like the standard library's.

<!-- stage: stretch1 -->
This stage runs your examples. `cargo test --doc` compiles each fenced code block in your doc comments as a small program that uses the crate from outside, runs it, and reports each one by item and line, such as `Plan::scale (line 144)`. The `doctest` check needs every one to pass. Run it now and three fail, the old examples:

- **`Plan`**: **E0451** "fields `area` and `materials` of struct `Plan` are private". It was written when the fields were public. Now they're private, so that `new` can refuse a plan for a bed with no area.
- **`Plan::new`**: it compiles but panics with "a plan must cover at least one square metre". `new` used to accept zero; now it doesn't, on purpose.
- **`Plan::save`**: **E0277** "the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)". rustdoc wraps an example's code in `fn main() { ... }`, which returns nothing, so `?` has nowhere to send an error.

Each of the three still has something worth showing, so fix them rather than delete them. rustdoc gives you four tools, and each fits somewhere:

- **Hidden lines.** A line in an example that starts with `# ` is compiled but not shown on the page. The rustdoc book's way to use `?` is to end the example with a hidden `Ok::<(), E>(())`, where `E` is the error type: rustdoc then wraps the code in a function that returns `Result<(), E>`. `(())` must be written with no space inside. When an example meets two error types, `Box<dyn std::error::Error>` takes either. Writing out a hidden `# fn main() -> Result<...> {` with `# Ok(())` and `# }` works too.
- **`should_panic`**: the example must compile, and passes only if it panics. You've met `#[should_panic]` on a test; this is the same idea for an example.
- **`no_run`**: the example is compiled but never run. It's for code that is right but shouldn't run in a test: one that writes files, sends email or needs the network.
- **`compile_fail`**: as in Ticket barrier, the example passes only if it fails to compile, so it can show what a caller can't write.

An attribute goes after the opening fence, alone or after `rust` with a comma: ```` ```no_run ```` or ```` ```rust,no_run ````. Here are two, on a library that isn't this one:

```rust
/// ```should_panic
/// use departures::Board;
///
/// Board::sample().cancel("no such train");
/// ```
///
/// ```
/// use departures::Board;
///
/// let board = Board::load("board.txt")?;
/// assert!(board.is_open());
/// # Ok::<(), departures::LoadError>(())
/// ```
```

There's also `ignore`, which skips the example altogether. It's almost never what you want, because an ignored example is never checked, and this stage's tests don't accept it.

What this stage needs:

- Every example passes under `cargo test --doc`, your own on `scale` included.
- `Plan::new`'s example is marked `should_panic`, and runs.
- The example that writes a `Plan` as a struct literal is marked `compile_fail`. It belongs on `Plan`, though `Plan::new`'s docs are a fair place too.
- `Plan::save`'s example is marked `no_run`, and passes its errors on with `?`. Run, it would fail: the folder it saves into, `plans/`, doesn't exist on your machine.
- No example is marked `ignore`, and none calls `unwrap` or `expect`. The Rust API Guidelines ask for `?` in examples, because a reader copies what they see, and unwrapping an error should be their choice.

As in core, some tests read `src/` as text to find the attributes, since a doc test that passes can't say which attribute it had. A block that isn't Rust, such as a sample of a saved file under ```` ```text ````, is fine anywhere, but it doesn't count as any of the examples above. While you work, an example under each item's prose reads best under an `# Examples` heading.

<!-- stage: stretch2 -->
The standard library's docs have sections that a reader looks for before calling anything: `# Errors` says when a function returns `Err`, and `# Panics` says when it panics. Clippy can check for both, with two lints from its `pedantic` group, which are off unless you switch them on. Add this line beside `#![warn(missing_docs)]`:

```rust
#![warn(clippy::missing_errors_doc, clippy::missing_panics_doc)]
```

Then clippy reports each public function that returns a `Result` with no `# Errors` section, and each one that can panic with no `# Panics` section:

```text
error: docs for function returning `Result` missing `# Errors` section
error: docs for function which may panic missing `# Panics` section
```

`missing_panics_doc` finds a panic by looking for `panic!`, `assert!`, `unwrap` and `expect` in the function's own body; it doesn't look inside the functions it calls. A section is a heading and then sentences that say *when*: "Returns `ParseError::NoArea` if the text doesn't start with an `Area` line." A `should_panic` example can sit under `# Panics` and show it happening.

The second half of the stage is links. In a doc comment, a name in square brackets is an *intra-doc link*: rustdoc finds the item and links to its page.

```rust
/// Departs from [`Board::platform`], or from [the main hall](Hall::Main).
```

Backticks inside the brackets show the name as code. `[`Board::platform`]`, `[Board::platform]` and `[the platform](Board::platform)` all link to the same place, and in a method's docs `Self::` means the type the method belongs to. The path is read from the module the item is in, so a bare `[`platform`]` in a method's docs finds nothing: give the type too.

What this stage needs:

- Both lints are on, and nothing allows them. `#![warn(clippy::pedantic)]` also counts, though it switches on many more lints than these two.
- `Plan::parse` and `Plan::save` have `# Errors` sections; `Plan::new` and `Plan::scale` have `# Panics` sections. Each section says when, in at least one line of text under its heading: clippy looks only for the heading, so a test reads the text.
- `Unit`'s docs link to `Plan::scale`, which does the rounding the unit decides; `Plan::parse`'s docs link to `ParseError` or its variants; and `Plan::save`'s docs link to `Plan::parse`, which reads the plan back.

The `clippy` check holds the sections. For the links, some tests read `src/` as text, and accept any of the spellings above. They check that a link is written, not that it leads anywhere. rustdoc's check for that runs when it builds the docs, so try `cargo doc` after you've added them. A link that leads nowhere is a warning, "unresolved link to `new`", with the label "no item named `new` in scope" under the link, and the note "`#[warn(rustdoc::broken_intra_doc_links)]` on by default".

<!-- stage: stretch3 -->
The crate has a `README.md`, written for the code-hosting site, with a description, an install line and a quick start. Your `//!` lines say much the same. Rather than keep the two in step by hand, make the README the crate's front page:

```rust
#![doc = include_str!("../README.md")]
```

`include_str!` reads a file when the crate is compiled, by a path relative to the file it's written in, and `#![doc = ...]` makes the text the crate's documentation, as `//!` lines would. Put the line at the top of `src/lib.rs`. Then decide what to do with your `//!` lines. If you keep them, rustdoc joins them onto the same page in the order they're written, so move anything they say that the README doesn't into the README, and then delete them.

From then on, each fenced block in the README is a doc test too, and two things are wrong:

- The install block has no language after its fence. rustdoc treats a block with no language as Rust, so it tries to compile `cargo add l8-planting-plan` and stops with "expected one of `!` or `::`, found `add`". Give the block a language that isn't Rust; `sh` is usual for a command.
- The quick start prints its answer. As a test, an example that only prints can't fail, so make it check its answer with `assert_eq!` instead.

The quick start writes out its own `fn main` rather than using hidden `#` lines, and should keep it: the code-hosting site doesn't know about rustdoc, and would show the `#` lines.

What this stage needs:

- `src/lib.rs` makes the README its docs with `include_str!`.
- The README's install block is still there, marked with a language that isn't Rust.
- The README's quick start runs as Rust and checks its answer with `assert_eq!` or `assert!`.
- Every doc test passes.

Some of this stage's tests read `README.md` as text, to see how its blocks are marked. `cargo doc --open` shows the README as the crate's front page.
