The Larder Lane cookery school pins a card on the kitchen wall for every recipe it teaches, and keeps the same recipes in a Rust library that prints the handouts. The cooks want a recipe in the code to read like the card on the wall, which is a job for macros. Over four stages you'll write a first `macro_rules!` macro, one that takes as many ingredients as you give it, and one that builds a whole recipe from any crate; then you'll read three macros somebody else wrote and say what each call comes to.

**The crate.** A library with no dependencies, edition 2021, and `#![forbid(unsafe_code)]` at the top of `src/lib.rs`. Everything you write goes in `src/lib.rs`. Each macro has `#[macro_export]` above it, which puts it at the root of the crate whichever module it's written in, so the tests call it as `l10_recipe_card::field!` or import it with `use l10_recipe_card::field;`. A macro without `#[macro_export]` can only be used in its own crate, below where it's defined, and the tests are another crate.

<!-- stage: core -->
**A first macro.** A `macro_rules!` macro is a list of arms, each a pattern and the code to write in its place. The pattern matches the tokens inside the call's brackets; `$name:kind` in a pattern captures a piece of the call, and the `kind`, its *fragment specifier*, says what sort of piece it must be:

```rust
#[macro_export]
macro_rules! jar_label {
    ($fruit:ident, $year:expr) => {
        format!("{} jam, {}", stringify!($fruit), $year)
    };
}

let label = jar_label!(damson, 2020 + 6);   // "damson jam, 2026"
```

The call is replaced, before type checking, by the code on the right with each `$name` filled in. `stringify!` turns tokens into a `&'static str` of their text, so `stringify!($fruit)` is `"damson"`. The fragment specifiers this challenge uses:

| Specifier | Matches | Example |
|---|---|---|
| `ident` | one name | `damson`, `serves` |
| `expr` | an expression | `2020 + 6`, `cards[1].trim()` |
| `ty` | a type | `u32`, `Vec<String>`, `std::num::NonZeroU8` |
| `literal` | one literal, such as a number or a string | `250`, `"Scones"` |
| `tt` | one token tree: a single token, or a whole `( )`, `[ ]` or `{ }` group | `flour`, `(rub in the butter)` |

**Why a macro and not a function.** A function's arguments are values. `damson` above isn't a value: there's no variable called `damson`, and the macro never asks for one; it uses the word. A function can't take a bare word, and it can't take a type in its list of arguments either. A macro can, because it works on the tokens of the call, not on what they evaluate to.

Write this macro in place of the starter's stub:

```rust
field!(card, name: Type)   // an Option<Type>
```

- `card` is any expression that gives a `&str`: a recipe card as text, one field to a line, such as `"serves: 12"`.
- `name` is a word: the field to look for. `Type` is the type to read its value as: any type that implements `FromStr`, such as `u32`, `String` or `std::num::NonZeroU8`.
- A line's name is the text before its first `:`, and its value the text after it, each with spaces trimmed from both ends. The field is the first line whose name is `name` exactly: looking for `oven` doesn't find `oven_temperature`.
- The macro gives `Some` of the value parsed with `str::parse::<Type>()`, or `None` if there's no such line or its value doesn't parse.
- `card` is worked out once.

```rust
const FLAPJACK: &str = "title: Flapjack\nserves: 12\noven_temperature: 180";

let serves: Option<u32> = field!(FLAPJACK, serves: u32);       // Some(12)
let title: Option<String> = field!(FLAPJACK, title: String);   // Some("Flapjack")
let hot: Option<i8> = field!(FLAPJACK, oven_temperature: i8);  // None: 180 is too big
```

**The stub.** The starter's `field!` has one arm, `($($anything:tt)*)`, which matches any tokens at all, so the tests build; its code panics with "not yet implemented: write the pattern and expansion of field!". Until you replace it, the test files also warn about variables they never use.

**Errors you'll meet.** A macro's errors come in two places, at the definition and at the call, and they read differently from a function's. These are rustc 1.100's:

- A capture with no kind, `($card, ...)`, is "missing fragment specifier", with a list of the valid ones.
- What may follow a fragment is limited, so that a later version of Rust can grow the syntax without changing what your macro matches. An `expr` may only be followed by `=>`, `,` or `;`, so `$name:expr : $ty:ty` is "`$name:expr` is followed by `:`, which is not allowed for `expr` fragments". An `ident` may be followed by anything.
- A call that doesn't match any arm is "no rules expected `u32`" (with the token it stopped at), pointing at the call, with a note saying what the arm was "trying to match".
- The code an arm writes has to make sense where it lands. `field!` is used as an expression, so it must expand to one expression. Code with a `let` in it needs a block of its own around it, which is why arms are often written `=> {{ ... }}`: the outer braces belong to the arm and the inner ones are a block in the expansion. Without the inner pair, rustc 1.100 reports "expected expression, found `let` statement" and "macro expansion ignores `found` and any tokens following".

**What the tests read.** One test passes a card that is a call to a closure counting how often it's called, and `cards[1].trim()`, so `card` must be an `expr` that appears in the expansion once. Another reads `serves: std::num::NonZeroU8`, a type of several tokens, which takes `ty`. Nothing checks whether you captured the name as an `ident` or a `tt`: both match one word, and `ident` is the one that says what you mean.

<!-- stage: stretch1 -->
**Repetition.** In a pattern, `$( ... ),*` matches what's inside the brackets any number of times, separated by commas. `*` means zero or more, `+` one or more and `?` zero or one; the token before the operator, here `,`, is the separator, and `?` can't have one. In the code on the right, `$( ... ),*` writes its contents out once for each match:

```rust
#[macro_export]
macro_rules! shout_all {
    ($($word:expr),* $(,)?) => {
        vec![$($word.to_uppercase()),*]
    };
}

let orders = shout_all!["tea", "toast", "marmalade",];   // ["TEA", "TOAST", "MARMALADE"]
```

`$(,)?` after the repetition allows one comma after the last item, as Rust does in a `vec!` or an array. A macro can be called with `( )`, `[ ]` or `{ }`; square brackets are the custom for one that builds a list. A metavariable captured inside a repetition must be used inside one: `vec![$word]` is "variable `word` is still repeating at this depth".

Add this struct and macro:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    pub name: &'static str,
    pub grams: u32,
}

ingredients![name => grams, ...]   // a Vec<Ingredient>
```

- Each ingredient is written `name => grams`: a word, then an expression for its weight.
- The `Vec` holds them in the order written, each `name` the word as written, so `golden_syrup => 100` is `Ingredient { name: "golden_syrup", grams: 100 }`.
- A comma after the last one is allowed, and `ingredients![]` is an empty `Vec`.

```rust
let flapjack = ingredients![oats => 250, butter => 125, golden_syrup => 2 * 50];
```

The tests call it with no ingredients, one, three and nine, so no fixed set of arms will do. Without `#[macro_export]`, the test file stops at its `use` line with **E0432** "unresolved import `l10_recipe_card::ingredients`", and the library warns "unused macro definition: `ingredients`".

<!-- stage: stretch2 -->
**Several arms, and a macro that calls itself.** A macro tries its arms in order, top to bottom, and uses the first that matches. A pattern can contain plain tokens, such as words, which the call must have just as written, and an arm's code can call the macro again, with different tokens, to reach another arm:

```rust
#[macro_export]
macro_rules! kettle {
    (boil) => { 100 };
    (warm) => { 60 };
    (twice $how:ident) => { $crate::kettle!($how) * 2 };
}

let degrees = kettle!(twice warm);   // 120
```

Arms that only the macro itself is meant to call are often given a first token callers wouldn't write, by custom `@`, such as `(@unit ...)`.

**`$crate`.** The code a macro writes lands in the caller's crate, and plain names in it are looked up there. A test file that hasn't imported `Recipe` can't see a bare `Recipe` in the expansion. `$crate` at the start of a path in a macro's code means "the crate this macro was defined in", from wherever it's called, so `$crate::Recipe` always finds it, and `$crate::kettle!` finds the macro even where the caller only wrote `l10_recipe_card::kettle!`.

**Hygiene.** The other kind of name works the other way. A local variable, or a label, that the macro's own code declares can't be seen by the tokens the caller passed in, and the caller's locals can't be seen by the macro's own code, even when the names are the same. The Reference calls this *mixed-site hygiene*: locals and labels are looked up where the macro was written, everything else where it was called. Items aren't covered: a `const` or a `fn` declared in a macro's expansion is visible to the caller's tokens beside it, and can take over one of the caller's own.

Add these types and the macro:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Amount {
    Grams(u32),
    Millilitres(u32),
    Whole(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub name: &'static str,
    pub amount: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    pub title: String,
    pub serves: u32,
    pub lines: Vec<Line>,
}
```

```rust
let soup = recipe! {
    title: "Leek and potato soup",
    serves: 4,
    leeks => 300 g,
    stock => 1200 ml,
    onion => 1,
};
```

- `title` and `serves` come first, in that order, each an expression: the title any `&str`, made into a `String`; `serves` a `u32`.
- Then any number of ingredients, each `name => number unit`. The number is a literal. The unit is `g` for `Amount::Grams`, `ml` for `Amount::Millilitres`, or left out for `Amount::Whole`. Any other unit is a compile error.
- The lines keep the order written, and a comma after the last part is allowed.

Last, the starter has a file `src/from_inside.rs` that isn't part of the crate yet: tests that call your macros from inside the crate. Add `#[cfg(test)] mod from_inside;` to `src/lib.rs` to make it part of the crate, and leave its tests as they are. A `source` check reads `src/lib.rs` for `mod from_inside`, and fails if it has `extern crate self`, a line that would let the crate name itself and so hide the mistake those tests are there to catch.

The number has to be a `literal` and not an `expr`, because of what may follow an `expr`: `$n:expr $($unit:ident)?` is "`$n:expr` may be followed by `$unit:ident`, which is not allowed for `expr` fragments".

**What the stage checks.**

- `tests/stretch2.rs` has no `use` for anything in your crate. It calls `l10_recipe_card::recipe!` and `l10_recipe_card::ingredients!` by their full paths, as another crate might. A macro whose code names `Recipe`, `Line`, `Amount`, `Ingredient` or `recipe!` without `$crate::` fails there with **E0422** "cannot find struct, variant or union type `Recipe` in this scope", or "cannot find macro `recipe` in this scope", even though the same macro works in the earlier stages' tests, which import those names. So this is where your stretch 1 macro needs `$crate` too.
- One test passes `title` and `serves` expressions that use the caller's own variables called `lines`, `recipe` and `title`, names a macro might well use for its locals. With `let` locals, hygiene keeps them apart whatever yours are called, so this test shows hygiene at work rather than catching a mistake: the one way to fail it is a `const` or `fn` of the same name in your expansion.
- The tests in `src/from_inside.rs` run with a `unit` check, `cargo test --lib`. They call `crate::recipe!` and `crate::ingredients!` from inside your own crate, where no path starts with the crate's name. So a macro that writes `::l10_recipe_card::Recipe` in place of `$crate::Recipe`, which works from the test files, fails there with **E0433** "cannot find `l10_recipe_card` in the list of imported crates". Only `$crate` works from both sides.
- A `doctest` check runs the two doc tests at the top of `src/lib.rs`; leave them there. One calls `recipe!` with `flour => 1000 g` and must build and pass. The other, marked `compile_fail`, calls it with `flour => 1 kg`. With an arm for each unit, `kg` is "no rules expected identifier `kg`", the build fails, and that doc test passes. A macro that captures any word and picks the unit with a `match` while the program runs compiles that call, and the doc test fails with "Test compiled successfully, but it's marked `compile_fail`." Until you write `recipe!`, the first fails, and the `compile_fail` one passes only because there's no `recipe!` to call.

<!-- stage: stretch3 -->
**Reading macros.** Most macros you'll meet you didn't write: in std, in crates, in code you review. Reading one means doing what the compiler does: find the arm the call matches, fill in its metavariables, and do the same again for any macro call in the result, until none is left. Then read the code that's left.

`examples/reading.rs` in the starter has three macros from the school's old recipe book:

```rust
macro_rules! half_batch {
    ($grams:expr) => {
        $grams / 2
    };
}

macro_rules! count_steps {
    () => {
        0
    };
    ($step:tt $($rest:tt)*) => {
        1 + count_steps!($($rest)*)
    };
}

macro_rules! season {
    ($dish:expr) => {{
        let salt = 2;
        $dish + salt
    }};
}
```

Work out, by reading, the number each of these calls comes to:

1. `half_batch!(300 + 100)`
2. `count_steps!(sift flour (rub in the butter) [add milk] knead bake)`
3. `season!(salt * 10)`, in a function that has `let salt = 5;` just before it

Write each answer in its own file in the challenge folder, next to `Cargo.toml`: the first in `HALF_BATCH.txt`, the second in `COUNT_STEPS.txt`, the third in `SEASON.txt`. Write just the number, in digits, with nothing else: not the expanded code, not a unit. A check compares each file with its answer, ignoring spaces and line breaks around it.

**Seeing an expansion for yourself.** Once you have an answer, you can check it. Nothing that comes with stable Rust prints an expansion. The compiler can, but only with an unstable option: on stable, `cargo rustc -- -Zunpretty=expanded` is "the option `Z` is only accepted on the nightly compiler". The ways people do it:

- **rust-analyzer**, if your editor uses it: put the cursor on a macro call and run "Expand macro recursively at caret".
- **`cargo expand`**, a separate tool: `cargo install cargo-expand`, then `cargo expand --example reading`. It runs the compiler's unstable option for you, so it works with a stable toolchain.
- **A nightly toolchain**, if you have one: `cargo +nightly rustc --example reading -- -Zunpretty=expanded`. If you don't, rustup's default settings make that command download and install the nightly without asking, which is over a gigabyte.
- **Running it.** Call the macro in `main` in `examples/reading.rs` and `cargo run --example reading` prints what it comes to.

None of these is needed for this stage, and none replaces reading. An expansion is printed as text, and text loses things the compiler knows. Keep in mind which tokens were captured as one `expr`, and which crate or which call each name came from, as you read. `stringify!` of a macro's code, a trick sometimes suggested on stable, shows the tokens with the metavariables filled in but not how they're grouped, so it can mislead.
