<!-- stage: core -->
The builder holds what has been chosen so far. The drink has no sensible default, so it starts as `None`; the size and shots start at their defaults, and the name starts empty, which `build` treats the same as no name.

```rust
pub struct OrderBuilder {
    drink: Option<Drink>,
    size: Size,
    shots: u8,
    name: String,
}

impl Order {
    pub fn builder() -> OrderBuilder {
        OrderBuilder { drink: None, size: Size::Regular, shots: 1, name: String::new() }
    }
}

impl OrderBuilder {
    pub fn drink(mut self, drink: Drink) -> Self {
        self.drink = Some(drink);
        self
    }

    // size, shots and name are the same shape

    pub fn build(self) -> Result<Order, OrderError> {
        let drink = self.drink.ok_or(OrderError::NoDrink)?;
        if self.name.trim().is_empty() {
            return Err(OrderError::NoName);
        }
        if self.shots == 0 {
            return Err(OrderError::NoShots);
        }
        let most = self.size.most_shots();
        if self.shots > most {
            return Err(OrderError::TooManyShots { asked: self.shots, most });
        }
        Ok(Order { drink, size: self.size, shots: self.shots, name: self.name })
    }
}

impl Size {
    fn most_shots(self) -> u8 {
        match self {
            Size::Small => 2,
            Size::Regular => 3,
            Size::Large => 4,
        }
    }
}
```

Compare the call sites. `Order::new("Sam", Drink::Latte, Size::Large, 2, true, false)` needs every argument, in the right order, every time. `Order::builder().drink(Drink::Latte).name(...)` names each choice, skips the ones with defaults, and takes them in any order. Adding a seventh choice later means a new method with a default, and no caller has to change: adding a seventh argument to `new` breaks every one of them.

The setters only remember. Checking in `build` means the rules are in one place and run once, against the finished set of choices, which is the only way to check a combination: three shots are fine until you know the cup is a small.

The Rust API Guidelines describe two kinds of builder. A *non-consuming* one takes and returns `&mut self`, so it can be set up over several statements without reassigning, as `std::process::Command` is. A *consuming* one, like this and `std::thread::Builder`, takes `self` by value; the guidelines suggest it when the final method needs to own what the builder holds. `build` here moves the name into the `Order` rather than cloning it, so consuming fits.

`ok_or` turns the missing drink into an error that `?` can return. Because `Order`'s fields are private, a caller can't write an `Order { .. }` literal, so `build` is the only way in, and its checks hold for every `Order` there is.

<!-- stage: stretch1 -->
Three signatures change, and their bodies each do one more thing:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Milk { Whole, Skimmed, Oat, Soya }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Syrup { Vanilla, Caramel, Hazelnut }

impl OrderBuilder {
    pub fn milk(mut self, milk: Milk) -> Self {
        self.milk = milk;
        self
    }

    /// Adds syrups to any already chosen.
    pub fn syrups(mut self, syrups: impl IntoIterator<Item = Syrup>) -> Self {
        self.syrups.extend(syrups);
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

// in Order::price
let milk = match self.milk {
    Milk::Whole | Milk::Skimmed => 0,
    Milk::Oat | Milk::Soya => 40,
};
let syrups = 30 * self.syrups.len() as u32;
small + size + extra_shots + milk + syrups
```

The builder gains `milk: Milk` and `syrups: Vec<Syrup>`, starting at `Milk::Whole` and empty, and `build` moves both into the `Order`.

`impl Into<String>` asks for what the method needs, a `String` it can keep, and lets the caller arrive with whatever they have. A `&str` is copied once, by `into()`. A `String` moves straight in: `name(&str)` would have made that caller lend it, only for the method to copy it again. `impl AsRef<str>` would accept the same arguments, but it hands you a borrow, and you'd copy every time even when given a `String` you could have kept.

`impl IntoIterator<Item = Syrup>` is the same idea for collections: anything a `for` loop could go through. `Vec::extend` takes exactly that, which makes `syrups` add rather than replace. A `Vec<Syrup>` parameter would turn away an array and make the caller of an iterator `collect` first; a `&[Syrup]` would turn away the iterator.

The enum is what the guidelines call conveying meaning through types, not `bool`. `.milk(Milk::Oat)` reads correctly to someone who has never seen the library, it can't be passed in the wrong place, and when the cart takes on almond milk, `Almond` is one more variant. Every `match` on `Milk` inside the crate without a `_` arm will then fail to compile until it handles almond, which is the compiler pointing at each place that needs a decision.

<!-- stage: stretch2 -->
Two attributes, an optional third on `build`, and a one-line fix that the first build after adding them points at:

```rust
impl Size {
    #[must_use = "this returns the larger size, without changing the original"]
    pub fn larger(self) -> Size { /* as before */ }
}

#[derive(Debug, Clone)]
#[must_use = "an order isn't taken until `build` is called"]
pub struct OrderBuilder { /* ... */ }

impl OrderBuilder {
    #[must_use = "the order is checked here, and an error says why it can't be made"]
    pub fn build(self) -> Result<Order, OrderError> { /* ... */ }
}

pub fn happy_hour(drink: Drink, size: Size, name: &str) -> Result<Order, OrderError> {
    let size = size.larger();
    Order::builder().drink(drink).size(size).name(name).build()
}
```

The bug is the most common one `#[must_use]` exists for. `size.larger();` reads like "make the size larger", but `larger` returns a new `Size` and changes nothing, so the statement makes a value and drops it, and the order goes out at the size that came in. The standard library marks its own functions like this, such as `str::trim`, whose message is "this returns the trimmed string as a slice, without modifying the original". Once `larger` is marked, rustc says "unused return value of `Size::larger` that must be used" at exactly that line. Shadowing `size` with the result is the fix; `let _ =` only tells the compiler the drop was on purpose.

On a type, the attribute covers every function that returns one, so there's no need to mark each setter: `.drink(...)` returns an `OrderBuilder`, and dropping it warns. Marking each setter with a bare `#[must_use]` as well is what `clippy::double_must_use` objects to. `std::thread::Builder` does the same, with the message "must eventually spawn the thread".

`build` is warned about without any help from you, because `Result` is `#[must_use]`. That is also why the test file can't check for it: a dropped `build()` warns either way. A message still earns its place: a dropped `build()` then gets two warnings, `Result`'s own, "this `Result` may be an `Err` variant, which should be handled", and one with your note, which says what was lost.

A `#[must_use]` warning is still only a warning, and a caller can scroll past it. That is why the stage pairs it with `-D warnings`, and why many projects run clippy that way in CI. The test file's `#[expect(unused_must_use)]` lines turn the same idea round: they fail the build if the warning doesn't come, which is how a crate can test that its own `#[must_use]` attributes are there.

<!-- stage: stretch3 -->
Derives for what the compiler can write, and impls for what only you know:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Size { Small, #[default] Regular, Large }    // Milk likewise, with Whole

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order { /* ... */ }

impl Drink {
    const ALL: [Drink; 6] = [Drink::Espresso, Drink::Americano, Drink::Latte,
                             Drink::Cappuccino, Drink::FlatWhite, Drink::Mocha];

    pub fn as_str(&self) -> &'static str {
        match self {
            Drink::Espresso => "espresso",
            // ...
            Drink::FlatWhite => "flat white",
            Drink::Mocha => "mocha",
        }
    }
}

impl fmt::Display for Drink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Drink {
    type Err = UnknownDrink;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Drink::ALL
            .into_iter()
            .find(|drink| drink.as_str().eq_ignore_ascii_case(text))
            .ok_or_else(|| UnknownDrink(text.to_string()))
    }
}

impl fmt::Display for Order {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} for {}", self.size, self.drink, self.name)
    }
}

impl Order {
    pub fn drink(&self) -> Drink { self.drink }
    pub fn syrups(&self) -> &[Syrup] { &self.syrups }
    // size, shots and milk like drink

    pub fn into_builder(self) -> OrderBuilder {
        OrderBuilder {
            drink: Some(self.drink),
            size: self.size,
            shots: self.shots,
            milk: self.milk,
            syrups: self.syrups,
            name: self.name,
        }
    }
}
```

`Size` gets a `Display` that writes `small`, `regular` or `large`, so the ticket's format string can use it.

The reason to be eager is the orphan rule: if `Order` had no `Debug`, a caller couldn't add one, and couldn't so much as call `unwrap_err` on a `Result<Order, _>`. The guidelines list `Copy`, `Clone`, `Eq`, `PartialEq`, `Ord`, `PartialOrd`, `Hash`, `Debug`, `Display` and `Default` as the ones that matter most. Each is a promise, though: `Order` derives `Eq` because nothing in it rules it out, and it has no `Default`, because an order with no drink isn't one the cart can make. Error types are asked for more: the guidelines' C-GOOD-ERR wants `std::error::Error` and `Display` on `OrderError` and `UnknownDrink`, which a crate on crates.io would add.

`as_str` borrows and costs nothing; `to_string`, which `Display` provides, builds a new `String`, which is what `to_` means; `into_builder` consumes the order and reuses its `String` and `Vec`. A getter without `get_` matches the standard library's `Vec::len` and `Path::parent`, and the guidelines keep `get` for when there's one obvious thing to get, as with `Cell::get`. The one list of names in `as_str` keeps `Display` and `FromStr` from drifting apart.
