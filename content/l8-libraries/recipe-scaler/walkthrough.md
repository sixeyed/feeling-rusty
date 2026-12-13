<!-- stage: core -->
Taking out `#[allow(missing_docs)]` turns one quiet block into a to-do list, and the list is the point of the lint: nobody has to remember which items were missed. The work is then the same shape each time. Here's `scale`, the item a caller most needs to understand:

```rust
/// Returns a copy of the recipe for a different number of people.
///
/// Every amount changes in proportion. Grams and millilitres round to
/// the nearest whole number, whole items round up, and anything that
/// was on the card stays on it with an amount of at least 1. The
/// recipe it's called on doesn't change.
///
/// # Examples
///
/// ```
/// use l8_recipe_scaler::Recipe;
///
/// let pancakes = Recipe::parse("Serves 4\n200 g plain flour\n3 eggs")?;
/// let for_six = pancakes.scale(6);
///
/// assert_eq!(for_six.ingredients()[0].amount, 300);
/// assert_eq!(for_six.ingredients()[1].amount, 5);
/// # Ok::<(), l8_recipe_scaler::ParseError>(())
/// ```
#[must_use]
pub fn scale(&self, serves: u32) -> Recipe
```

The summary says what comes back, in the words a caller would search for, and stands alone in a list of methods. The detail answers the questions the signature raises: which way does it round, and is `self` changed? The example asserts on the egg, 3 for four becoming 5 for six, because 4.5 eggs rounding *up* is the thing a reader wouldn't guess. An example that only prints shows how to call the function but not what it returns. (The hidden last line is stretch 1's; without it, a version built with `Recipe::new` works as well.)

Short items get short docs. A variant or a field needs one sentence, and the standard library's are often no longer than "The name of the ingredient, such as `"plain flour"`." The crate's `//!` lines are the front page: say in the first line who the crate is for, as the rustdoc book suggests, so a reader can tell from one line whether it's the crate they need.

The tests check the shape: a summary sentence first, an example that asserts. They can't check that the sentence is true, which is why it's worth reading the page `cargo doc --open` builds the way a stranger would.

<!-- stage: stretch1 -->
Three examples, three diagnoses. The `Recipe` example's code is right about what it shows, a struct literal, and wrong about the result: since the fields went private it can't compile, and that is worth telling a caller, because it's why `new` can be trusted. So it becomes a `compile_fail` example with a sentence saying so:

```rust
/// The fields are private, so a recipe that serves nobody can't be written
/// as a struct literal; [`Recipe::new`] is the only way in, and it checks.
///
/// ```compile_fail
/// use l8_recipe_scaler::Recipe;
///
/// let recipe = Recipe { serves: 0, ingredients: Vec::new() };
/// ```
```

The `new` example shows the new rule happening, so it keeps its code and gains `should_panic`. The `save` example is the one with code to change:

```rust
/// ```no_run
/// use l8_recipe_scaler::Recipe;
///
/// let omelette = Recipe::parse("Serves 1\n3 eggs\n10 g butter")?;
/// omelette.save("cards/omelette.txt")?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
```

`?` replaces `unwrap`, as the API Guidelines ask, and the hidden line gives the example a `Result` to return. `parse` fails with a `ParseError` and `save` with an `io::Error`, and `Box<dyn std::error::Error>` is a type both convert into. `no_run` keeps it from writing a file into whatever folder the tests run in, while still proving it compiles: if `save`'s signature changes, this example breaks.

A `compile_fail` example has a weakness: it passes if the code fails to compile for *any* reason, a typo included. Keep it short, and check it fails for the reason you meant by taking the attribute off once and reading the error. rustdoc also accepts an error code, written `compile_fail,E0451`, but stable Rust doesn't check it: an example marked with the wrong code still passes.

`ignore` would have made all three go green without fixing anything, which is why the guidelines and this stage avoid it: an ignored example is never checked, so nothing tells you when it goes wrong.

<!-- stage: stretch2 -->
With the two lints on, clippy names four functions. Each section answers one question, *when*, in terms the caller controls:

```rust
/// Reads a recipe card written as text.
///
/// The first line is `Serves` and a number. Each line after it is an
/// amount, an optional unit (`g` or `ml`) and a name, such as
/// `200 g plain flour` or `2 eggs`. Blank lines are skipped. A card
/// written by [`Recipe::save`] reads back as the same recipe.
///
/// # Errors
///
/// Returns [`ParseError::NoServes`] if the card doesn't start with a
/// `Serves` line for at least one person, and [`ParseError::BadLine`]
/// for the first line after it that has no amount or no name.
pub fn parse(card: &str) -> Result<Recipe, ParseError>
```

```rust
/// Creates a recipe for `serves` people from its ingredients.
///
/// # Panics
///
/// Panics if `serves` is zero: a recipe always feeds somebody.
///
/// ```should_panic
/// use l8_recipe_scaler::Recipe;
///
/// let nobody = Recipe::new(0, Vec::new());
/// ```
```

The links turn the docs into a web: `Unit` says how [`Recipe::scale`] rounds it, `save` says that [`Recipe::parse`] reads its card back, and `parse` links each variant it can return. Linking the variants, not only `ParseError`, takes the reader straight to the case they're handling.

The lints only look for the heading. An `# Errors` section that says "Returns an error if something goes wrong" satisfies clippy and tells nobody anything; the convention is to name the conditions, and where there's an error type, the variants. `missing_panics_doc` also has blind spots: it sees `assert!`, `panic!`, `unwrap` and `expect` in the body, but not a panic in a function called from it, nor an index out of bounds. `scale` would panic through `new` even without its own `assert!`, and the docs should say so either way.

`cargo doc` checks the links. rustdoc's `broken_intra_doc_links` lint is on by default, but it runs only when the docs are built, which is why the tests can only see that a link is written. To make a broken link stop the build, a project can add `#![deny(rustdoc::broken_intra_doc_links)]` and run `cargo doc` in its CI.

<!-- stage: stretch3 -->
One line makes the README the front page:

```rust
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]
#![warn(clippy::missing_errors_doc, clippy::missing_panics_doc)]
```

The path is relative to `src/lib.rs`, so `../` climbs to the crate's folder. Now there's one copy of the crate's description, and the README's example is a test: a change to `Recipe::scale` that breaks the quick start breaks `cargo test`, instead of being found by the first person who copies it.

That's also why two things in the README had to change. A fence with no language means Rust to rustdoc, though to a code-hosting site it only means "code", so the install block now says what it is:

````markdown
```sh
cargo add l8-recipe-scaler
```
````

And the quick start asserts instead of printing:

```rust
let for_five = risotto.scale(5);
assert_eq!(for_five.to_string(), "Serves 5\n375 g rice\n1000 ml stock\n5 shallots\n");
```

Two servings to five is two and a half times: 150 g of rice becomes 375, and two shallots become five. The assertion is also documentation, since it shows the reader the exact card they'll get.

The README keeps its written-out `fn main`. Hidden `#` lines are a rustdoc feature; a code-hosting site shows them as they are, so in a file read in both places the plain form is the safe one.

Most popular crates have front pages like this: a sentence on what the crate is for, how to add it, and a quick start that runs. The rustdoc book's "How to write documentation" asks for exactly that, an example "in a real world setting", and a doc test is what keeps it true.
