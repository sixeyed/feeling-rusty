<!-- stage: core -->
The pattern is the call with holes in it, and the code is the Rust you'd write by hand with the holes filled:

```rust
#[macro_export]
macro_rules! field {
    ($card:expr, $name:ident : $ty:ty) => {
        $card
            .lines()
            .find_map(|line| {
                let (key, value) = line.split_once(':')?;
                (key.trim() == stringify!($name)).then(|| value.trim())
            })
            .and_then(|value| value.parse::<$ty>().ok())
    };
}
```

The `,` and `:` in the pattern are plain tokens: the call must have them where the pattern does. The three captures each do something a function couldn't. `$name` is a word that's never evaluated, only turned into text by `stringify!`, which is why a variable called `serves` in the caller makes no difference. `$ty` is a type in an argument list. And `$card` is an expression that's pasted in, not a value that's passed: if the code mentioned `$card` twice, the caller's expression would run twice, which is what the counting test is there to catch. When an expansion needs a capture more than once, bind it to a local first.

The choice of specifier matters to what follows it. `ident` and `tt` can be followed by anything, but an `expr` or a `ty` swallows as many tokens as can belong to it, so Rust limits what may come after one, to keep a future change to the language's syntax from changing what an old macro matches. That's why `$card:expr` is followed by `,` and the name is an `ident` rather than an `expr`. The Reference's "Follow-set ambiguity restrictions" lists the rules.

A generic function, `field::<u32>(card, "serves")`, could do this job too. The macro buys the spelling: the call reads like the card's line. That is usually the honest reason for a small macro, and when a function would read just as well, write the function: it's easier to read, gets better error messages, and its arguments are type-checked where they're written.

<!-- stage: stretch1 -->
One ingredient's pattern, inside a repetition, and one ingredient's code, inside the same repetition:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    pub name: &'static str,
    pub grams: u32,
}

#[macro_export]
macro_rules! ingredients {
    ($($name:ident => $grams:expr),* $(,)?) => {
        vec![$($crate::Ingredient { name: stringify!($name), grams: $grams }),*]
    };
}
```

The `$( ... ),*` in the code runs once for each time the pattern's repetition matched, and the `,` after it puts commas between the copies, inside `vec![]`'s own brackets. The rule is that each metavariable is used at the same depth of repetition it was captured at: `$name` and `$grams` were captured inside one `$( )*`, so they can only be used inside one, and the two always come in step, the same number of each. `$(,)?` is a separate optional repetition, with nothing captured, that soaks up a last comma.

The `$crate::` is from stretch 2; in this stage `Ingredient` works too, because this stage's tests import it, which is exactly why stretch 2's tests don't.

`=>` can follow an `ident` freely, and it's also one of the three tokens allowed after an `expr`, which is why `name => grams` with an expression for the weight is a pattern Rust accepts. `name: grams` would have been fine too; `grams kg` would not.

A fixed number of arms can't do this, and a function can't take a variable number of arguments, which is the other everyday reason for a macro: `vec!`, `println!` and `format!` are all macros for that reason. The other way to take a list is a *muncher*, a macro that handles the first item and calls itself on the rest; it's how you'd parse a list whose items need different arms, and it's what the next stage's `count_steps!` does. For a list of items of one shape, a repetition is simpler, and it compiles faster, since a muncher expands once per item.

<!-- stage: stretch2 -->
Three internal arms choose the `Amount`, and one main arm reads the card:

```rust
#[macro_export]
macro_rules! recipe {
    (@amount $n:literal g) => {
        $crate::Amount::Grams($n)
    };
    (@amount $n:literal ml) => {
        $crate::Amount::Millilitres($n)
    };
    (@amount $n:literal) => {
        $crate::Amount::Whole($n)
    };
    (
        title: $title:expr,
        serves: $serves:expr
        $(, $name:ident => $n:literal $($unit:ident)?)*
        $(,)?
    ) => {
        $crate::Recipe {
            title: String::from($title),
            serves: $serves,
            lines: vec![$($crate::Line {
                name: stringify!($name),
                amount: $crate::recipe!(@amount $n $($unit)?),
            }),*],
        }
    };
}
```

The main arm takes any word as a unit, and the inner call decides. `flour => 1 kg` matches the main arm, and then `recipe!(@amount 1 kg)` matches none of the three, so the build stops with "no rules expected identifier `kg`" and a note "while trying to match `g`". That's the doc test's job: proving the mistake is caught by the compiler. A `match stringify!($($unit)?)` would turn it into a panic in a running kitchen.

Each ingredient starts with the comma before it, which is what lets a card end after `serves` with or without a comma, and with or without ingredients. The unit is captured inside `$( )?`, so it's forwarded the same way, `$($unit)?`: a capture inside a repetition is used inside one, even an optional one.

`$crate::` goes on every path to the crate's own items, and on the call to `recipe!` itself: in a crate that wrote `l10_recipe_card::recipe!` and imported nothing, a bare `recipe!` doesn't exist. `String` and `vec!` are found the same way, at the call site, among the names the compiler puts in scope in every crate that uses std (`String` comes from the standard library prelude; `vec!` isn't in that module, but std's macros are in scope by the same kind of arrangement); a macro for crates that might not use std would write `::std::string::String` or reach for `alloc`. Writing the crate's name, `::l10_recipe_card::Recipe`, works from every other crate and not from this one, which has no path with its own name in it: that's what `src/from_inside.rs` catches. Hygiene covers the macro's own locals and labels (this macro has none), not paths and not items, which is why `$crate` exists at all.

<!-- stage: stretch3 -->
The answers are 200, 6 and 52. Here is each expansion, written as the compiler sees it.

`half_batch!(300 + 100)` captures `300 + 100` as one `expr`, and it goes back in as one piece:

```rust
(300 + 100) / 2   // 200
```

rustc's printer writes the brackets in. Pasting the text, as C's preprocessor would, gives `300 + 100 / 2`, which is 350: that's what `stringify!` of the code shows, and why it misleads. The Reference says a forwarded fragment is "an opaque AST of the fragment type".

`count_steps!` peels one token tree off the front each time. `(rub in the butter)` and `[add milk]` are one tree each, so the call has six, not eleven:

```rust
1 + (1 + (1 + (1 + (1 + (1 + 0)))))   // 6
```

It's a muncher: seven calls of the macro, six through the second arm and the last, with nothing left, through the first. Munchers are how a macro reads input whose items aren't all the same shape, and each recursion counts against the compiler's limit of 128 by default (`#![recursion_limit]` raises it).

`season!(salt * 10)` expands to text that looks like this:

```rust
{
    let salt = 2;
    salt * 10 + salt
}
```

Read as text, that's 22. But the first `salt` in `salt * 10` came from the caller, and hygiene keeps it the caller's `salt`, which is 5; only the last `salt` is the macro's 2. So it's 50 + 2, which is 52. The printed expansion can't show you the difference. A nightly compiler can, with `-Zunpretty=expanded,hygiene`, which marks each name with where it came from: the two `salt`s get different marks.

So reading a macro takes two things that text drops: where each fragment begins and ends, and where each name was written. `cargo expand` and rust-analyzer's "Expand macro recursively" save you the mechanical steps, but you still need both of those in your head to read what they print.
