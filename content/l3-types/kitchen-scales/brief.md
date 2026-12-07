A bakery's recipe scaler does its sums in a small library: weights of flour and salt in grams, volumes of water in millilitres. Both are plain `u32`s, so to the compiler a weight and a volume are the same thing, and the code in `src/lib.rs` already passes one where the other belongs. Your job is to give each unit a type of its own so that kind of mistake stops compiling, then make those types pleasant to use.

The functions keep doing what they do now. What changes is what they accept and return.

<!-- stage: core -->
Add two tuple structs, each wrapping a `u32`, with the field public so the tests can read it:

```rust
pub struct Grams(pub u32);
pub struct Millilitres(pub u32);
```

Then change every function in `src/lib.rs` to use them in place of bare numbers. Servings and percentages stay as `u32`, because they aren't amounts of anything:

```rust
pub fn scale_grams(amount: Grams, from: u32, to: u32) -> Grams
pub fn scale_millilitres(amount: Millilitres, from: u32, to: u32) -> Millilitres
pub fn water_weight(water: Millilitres) -> Grams
pub fn hydration(flour: Grams, water: Millilitres) -> u32
pub fn dough_weight(flour: Grams, water: Millilitres, salt: Grams) -> Grams
pub fn dough_summary(flour: Grams, water: Millilitres, salt: Grams) -> String
```

**The tests for this stage will not compile until the types exist**, so expect a screen of errors the first time you run them. That is the tests calling the functions the new way.

```rust
scale_grams(Grams(250), 4, 6).0                         // 375
water_weight(Millilitres(350)).0                        // 350
hydration(Grams(500), Millilitres(350))                 // 70
dough_summary(Grams(500), Millilitres(350), Grams(10))
// "500 g flour, 350 ml water, 10 g salt: 860 g of dough at 70% hydration"
```

There are two mix-ups in the starter. One gives a wrong answer, and a test catches it. The other happens to give the right number today, and no test could catch it. You don't need to hunt for either: once the signatures change, the compiler points at both. Fix them the way the compiler suggests, by passing the right value, not by changing a signature back.

Two more errors will turn up in `dough_summary`. The first is from `format!`: "`Grams` doesn't implement `std::fmt::Display`", which means `{}` doesn't know how to print your new type. Print the number inside instead. `{flour.0}` isn't allowed inside the braces, so write `{}` in the string and pass `flour.0` and the others as arguments after it. The second is "use of moved value". A `u32` is copied every time you pass it, but a struct you have just defined is moved, so once `flour` has gone to `dough_weight` it can't go to `hydration` as well. Put this line above both structs to make them copy like the numbers they replace:

```rust
#[derive(Clone, Copy)]
```

Derive nothing else yet. The tests compare amounts by reading the number inside with `.0`, and that is all this stage needs.

<!-- stage: stretch1 -->
Writing `.0` everywhere gets old. The tests for this stage compare, print and order amounts directly, so extend the derive line on both types to:

```rust
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
```

Add the three new ones one at a time and read the errors as you go. Each buys something specific: `assert_eq!(scale_grams(Grams(250), 4, 6), Grams(375))` needs two of them (one to compare, one to print the values if the assertion fails), and `Grams(90) < Grams(100)` needs the third.

Then add a function that relies on them:

```rust
pub fn heaviest(amounts: &[Grams]) -> Option<Grams>
```

It returns the largest weight in the slice, or `None` if the slice is empty. It borrows the slice, so it has to copy the winning amount out of it.

```rust
heaviest(&[Grams(200), Grams(450), Grams(90)])   // Some(Grams(450))
heaviest(&[])                                    // None
format!("{:?}", Grams(250))                      // "Grams(250)"
```

<!-- stage: stretch2 -->
The scaler needs settings: how many people the recipes in the book serve, and the weight of the empty bowl sitting on the scales (the *tare*). Add this struct, deriving `Debug` and `PartialEq` on it:

```rust
pub struct Settings {
    pub servings: u32,
    pub tare: Grams,
}

impl Settings {
    pub fn net_weight(&self, reading: Grams) -> Grams
    pub fn for_people(&self, amount: Grams, people: u32) -> Grams
}
```

- `net_weight` is the reading on the scales minus the tare. A reading lighter than the bowl is `Grams(0)`, never a panic.
- `for_people` scales `amount` from a recipe for `servings` people to one for `people`, rounded down like `scale_grams`.

`Settings::default()` must give recipes for four and no bowl, and the tests build settings by changing one field and taking the defaults for the rest:

```rust
Settings::default()                                // Settings { servings: 4, tare: Grams(0) }
let bowl = Settings { tare: Grams(320), ..Settings::default() };
bowl.net_weight(Grams(820))                        // Grams(500)
Settings::default().for_people(Grams(400), 6)      // Grams(600)
```

Start by adding `Default` to the derive lines of `Grams`, `Millilitres` and `Settings`, and run the tests to see what a derived default gives you. Then take it off `Settings` and write `impl Default for Settings` by hand. It has this shape, and the body is yours:

```rust
impl Default for Settings {
    fn default() -> Self { ... }
}
```

Keep it derived on the two amount types: `Grams::default()` must be `Grams(0)`.

This stage is also checked with clippy: `cargo clippy --all-targets -- -D warnings` must be clean.

<!-- stage: stretch3 -->
`scale_grams(Grams(250), 0, 6)` divides by zero and panics. A recipe for nobody makes no sense, so make it impossible to ask for one. Add a newtype whose field is *private*, so the only way to make one is through a constructor that checks the rule:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZeroServings;

pub struct Servings(u32);   // no `pub` on the field

impl Servings {
    pub fn new(count: u32) -> Result<Servings, ZeroServings>
    pub fn get(self) -> u32
}

impl Grams {
    pub fn scaled(self, from: Servings, to: Servings) -> Grams
}

impl Millilitres {
    pub fn scaled(self, from: Servings, to: Servings) -> Millilitres
}
```

`Servings` needs `Debug`, `Clone`, `Copy` and `PartialEq` too. `new` refuses zero with `Err(ZeroServings)`. The two `scaled` methods do what `scale_grams` and `scale_millilitres` do, rounding down the same way, but they can't divide by zero. Leave the old functions in place: the earlier tests still use them.

```rust
Servings::new(0)                                  // Err(ZeroServings)
let four = Servings::new(4)?;
let six = Servings::new(6)?;
Grams(250).scaled(four, six)                      // Grams(375)
six.get()                                         // 6
```
