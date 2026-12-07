<!-- stage: core -->
A `u32` says how big a number is, not what it counts. In the starter, `hydration(flour: u32, water: u32)` accepts its arguments either way round, and `dough_summary` did call it the wrong way round: `hydration(water, flour)` works out 500 as a percentage of 350 and prints 142%. Names on parameters are documentation, and the compiler doesn't read documentation.

A newtype is a tuple struct with one field that gives a plain value a new name and a new type. `Grams(500)` and `Millilitres(500)` hold the same number but are as different to the compiler as a `String` and a `bool`. A `Grams` is the same size in memory as a `u32`, so the safety costs nothing at run time.

```rust
#[derive(Clone, Copy)]
pub struct Grams(pub u32);

#[derive(Clone, Copy)]
pub struct Millilitres(pub u32);

pub fn scale_grams(amount: Grams, from: u32, to: u32) -> Grams {
    Grams(amount.0 * to / from)
}

pub fn scale_millilitres(amount: Millilitres, from: u32, to: u32) -> Millilitres {
    Millilitres(amount.0 * to / from)
}

pub fn water_weight(water: Millilitres) -> Grams {
    Grams(water.0)
}

pub fn hydration(flour: Grams, water: Millilitres) -> u32 {
    water_weight(water).0 * 100 / flour.0
}

pub fn dough_weight(flour: Grams, water: Millilitres, salt: Grams) -> Grams {
    Grams(flour.0 + water_weight(water).0 + salt.0)
}

pub fn dough_summary(flour: Grams, water: Millilitres, salt: Grams) -> String {
    let total = dough_weight(flour, water, salt);
    let percent = hydration(flour, water);
    format!(
        "{} g flour, {} ml water, {} g salt: {} g of dough at {percent}% hydration",
        flour.0, water.0, salt.0, total.0
    )
}
```

The second mix-up was `dough_weight(flour, salt, water)`. It added the same three numbers, because `water_weight` just hands its number back, so the total was right by luck. Make the liquid milk, which is a little heavier than water, and the same slip would quietly give the wrong weight. No test on the output could have seen it; the types did.

`water_weight` is now the one honest bridge between the two units. Everywhere else, mixing them needs a deliberate `.0`, which stands out in review.

The `#[derive(Clone, Copy)]` line is there because `dough_summary` uses `flour` three times. A new struct is moved when you pass it, not copied, until you say it may be copied. The next stage looks at what that line and its neighbours do.

Adding `Grams + Grams` with a real `+` needs a trait implementation, which comes later, once you've met traits. Until then, unwrap, add and wrap.

<!-- stage: stretch1 -->
`derive` asks the compiler to write the code for a standard ability, based on the fields. For a struct with one `u32` field, each derived ability behaves just as it does on the `u32`:

- `Debug` lets `{:?}` print the value, as `Grams(250)`. `assert_eq!` needs it to show you both sides when they differ.
- `PartialEq` gives `==` and `!=`, comparing the fields.
- `PartialOrd` gives `<`, `>`, `<=` and `>=`. It needs `PartialEq` alongside it.
- `Clone` gives `.clone()`, an explicit copy.
- `Copy` says a plain bit-for-bit copy is a complete copy, so Rust copies the value on every use instead of moving it. It needs `Clone`, and it is only allowed when every field is `Copy` too: a `String` field would rule it out.

None of these are switched on by default, because none suit every type. A type that owns a file handle shouldn't be `Copy`. A password perhaps shouldn't print with `Debug`. You choose per type.

```rust
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Grams(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Millilitres(pub u32);

pub fn heaviest(amounts: &[Grams]) -> Option<Grams> {
    let mut most = *amounts.first()?;
    for &amount in amounts {
        if amount > most {
            most = amount;
        }
    }
    Some(most)
}
```

`heaviest` uses three of them. `amounts.first()` is an `Option<&Grams>`; `?` returns `None` for an empty slice, and `*` copies the `Grams` out from behind the reference, which needs `Copy`. `for &amount in amounts` copies each element the same way. `amount > most` needs `PartialOrd`. Without `Copy` you would keep a `&Grams` while looping and `.clone()` the winner at the end.

The ordering derives only compare a type with itself. `Grams(90) < Millilitres(100)` still doesn't compile, which is the point of the whole challenge.

Experienced developers often add `Eq`, `Ord` and `Hash` as well, which say the comparison is total and let the type be a `HashMap` key or be sorted with `sort()`. They suit a `u32` newtype and would be a fine addition here.

<!-- stage: stretch2 -->
`Default` gives a type a value to start from. Derived, it builds each field from that field's own default, so `#[derive(Default)]` on `Grams` gives `Grams(0)`. A struct can only derive it when every field has one, which is why `Settings` can't derive `Default` until `Grams` does.

Derive it on `Settings` too and the tests tell you the problem: `servings` comes out as `0`. A recipe for nobody is no default at all, and `for_people` would divide by it. When the type's zero isn't the right starting value for even one field, write the impl yourself:

```rust
#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct Grams(pub u32);

#[derive(Debug, PartialEq)]
pub struct Settings {
    pub servings: u32,
    pub tare: Grams,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            servings: 4,
            tare: Grams::default(),
        }
    }
}

impl Settings {
    pub fn net_weight(&self, reading: Grams) -> Grams {
        Grams(reading.0.saturating_sub(self.tare.0))
    }

    pub fn for_people(&self, amount: Grams, people: u32) -> Grams {
        scale_grams(amount, self.servings, people)
    }
}
```

`Millilitres` gets `Default` in its derive line the same way.

The common mistake is the opposite one: writing `impl Default for Grams { fn default() -> Self { Grams(0) } }` by hand. It works, and clippy's `derivable_impls` lint rejects it, because the derive says the same thing in one word and can't drift out of date when a field is added.

The payoff is struct update syntax. `Settings { tare: Grams(320), ..Settings::default() }` names the fields you care about and takes the rest from the default, so callers don't break when a new setting is added later.

`net_weight` reads `self.tare` through a `&self` and passes it on, which only works because `Grams` is `Copy`. `saturating_sub` stops at zero instead of panicking on a reading lighter than the bowl; `if reading.0 > self.tare.0 { ... } else { Grams(0) }` does the same job.

<!-- stage: stretch3 -->
The newtypes so far only stop mix-ups. A newtype can also carry a rule: every `Servings` that exists is at least one. The trick is the missing `pub` on the field. Outside `lib.rs` nobody can write `Servings(0)`, so the only way to get a `Servings` is through `new`, and `new` checks.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZeroServings;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Servings(u32);

impl Servings {
    pub fn new(count: u32) -> Result<Servings, ZeroServings> {
        if count == 0 {
            Err(ZeroServings)
        } else {
            Ok(Servings(count))
        }
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

impl Grams {
    pub fn scaled(self, from: Servings, to: Servings) -> Grams {
        Grams(self.0 * to.0 / from.0)
    }
}

impl Millilitres {
    pub fn scaled(self, from: Servings, to: Servings) -> Millilitres {
        Millilitres(self.0 * to.0 / from.0)
    }
}
```

Compare `scaled` with `scale_grams`. The arithmetic is identical, but `scale_grams(Grams(250), 0, 6)` panics, while `scaled` can't: the zero was refused when the `Servings` was made, long before any division. The check happens once, at the edge, and every function that takes a `Servings` gets to rely on it without checking again. This is often called "parse, don't validate".

`ZeroServings` is a unit struct, a type with no fields at all. With only one way to fail, there is nothing for an error to carry, and a named type reads better in a signature than `()`. If you later add a maximum, it can grow into an enum like `VendError`.

The tests show the caller's side: a test function can return `Result<(), ZeroServings>`, and `Servings::new(4)?` either gives the value or ends the test with the error.

The tests can't check that the field is private, because code that builds `Servings(0)` from outside simply wouldn't compile, and a test file can't hold code that doesn't compile. Check it yourself: there should be no `pub` inside `Servings(...)`.

`get` is how other code reads the number. There is no `set`; a `Servings` that could be changed to zero after it was made would undo the whole idea.
