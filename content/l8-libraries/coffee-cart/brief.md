Beanpole is a coffee cart outside Hollins Lane station, and its till takes orders through a small Rust library. Until now only the till has called it, but the owners are opening a second cart and a phone app, and both will use the same library. This level is about writing crates for other people, and this challenge starts with the part they touch first: the API. Over four stages you'll give the library a builder for orders, arguments that read well at the call site, attributes that stop a caller dropping a result, and the traits and names a Rust developer expects to find.

<!-- stage: core -->
Here is how the old till code made an order:

```rust
let order = Order::new("Sam", Drink::Latte, Size::Large, 2, true, false);
```

It works, but what are `2`, `true` and `false`? You can only tell by opening the definition, and nothing stops someone swapping the two `bool`s. Six arguments, every one of them needed at every call, even when the customer only wants "a latte". And `new` can't refuse an order the cart can't make, short of panicking.

A *builder* fixes all three. It is a second type that collects the choices one method at a time, each named for what it sets, with defaults for anything not chosen, and a final `build` that checks the lot and returns a `Result`. Here is the shape, on a builder for printed banners:

```rust
pub struct BannerBuilder {
    text: Option<String>,
    colour: Colour,
}

impl Banner {
    pub fn builder() -> BannerBuilder {
        BannerBuilder { text: None, colour: Colour::Black }
    }
}

impl BannerBuilder {
    pub fn colour(mut self, colour: Colour) -> Self {
        self.colour = colour;
        self
    }

    pub fn build(self) -> Result<Banner, BannerError> {
        // check the choices, then make the Banner
    }
}

let banner = Banner::builder().text("Grand opening").colour(Colour::Red).build()?;
```

Each method takes the builder by value and hands it back, which is what lets the calls chain. `mut self` is `self` that the method may change, the way `mut` on any other parameter works.

The starter has `Drink`, `Size`, `OrderError`, and an `Order` with private fields and two methods already written: `price`, and `name`, which returns the name on the cup. What's left is the builder:

```rust
impl Order {
    pub fn builder() -> OrderBuilder
}

impl OrderBuilder {
    pub fn drink(self, drink: Drink) -> Self
    pub fn size(self, size: Size) -> Self
    pub fn shots(self, shots: u8) -> Self
    pub fn name(self, name: String) -> Self
    pub fn build(self) -> Result<Order, OrderError>
}
```

```rust
let order = Order::builder()
    .drink(Drink::Latte)
    .size(Size::Large)
    .shots(2)
    .name(String::from("Sam"))
    .build()?;
order.price()   // 410, in pence
```

`OrderBuilder`'s fields are yours to choose. A size that isn't chosen is `Size::Regular`, shots that aren't set are 1, and the methods can be called in any order; if one is called twice, the second call wins. `build` checks the choices and returns the first of these that applies, in this order:

- no drink chosen: `OrderError::NoDrink`
- no name, or a name that is only spaces: `OrderError::NoName`
- zero shots: `OrderError::NoShots`
- more shots than the cup holds, which is 2 for a small, 3 for a regular and 4 for a large: `OrderError::TooManyShots { asked, most }`, such as `TooManyShots { asked: 3, most: 2 }` for three shots in a small

Otherwise it returns the `Order`. Because `Order`'s fields are private, `build` is the only way anyone outside the crate can get one, so every `Order` in the world is one the cart can make: `price` never sees zero shots.

Leave `happy_hour`, at the bottom of `lib.rs`, alone for now; stretch 2 comes back to it.

On the way you may meet:

- **E0594** "cannot assign to `self.drink`, as `self` is not declared as mutable", from a setter whose `self` isn't `mut self`.
- **E0277** "the `?` operator can only be used on `Result`s, not `Option`s, in a method that returns `Result`", if you put `?` after an `Option` field in `build`. The label suggests what to use instead.

<!-- stage: stretch1 -->
The builder made the call site readable. Now make it pleasant to write, with three changes a caller will notice.

**A name that takes either kind of string.** `name(String)` makes a caller with a `&str` write `.name("Sam".to_string())`, and `name(&str)` would make one with a `String` borrow it, only for you to copy it again. Take anything that converts into a `String`, the way Playlist's `add` took anything that converts into a `Track`:

```rust
pub fn name(self, name: impl Into<String>) -> Self
```

A `&str` is copied once, by `into()`; a `String` is moved in with no copy at all. The tests call `.name("Sam")`, `.name(String::from("Ali"))` and `.name(format!(...))`.

**An enum, not a `bool`.** Customers want oat milk. The quick way is `.oat_milk(true)`, and the old till went further and put two bare `bool`s in a row. But the cart also has skimmed and soya, and a `bool` can only say yes or no: adding soya would mean a second `bool`, and nothing would stop a caller asking for both. An enum names each choice at the call site and can grow a variant later:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Milk { Whole, Skimmed, Oat, Soya }

pub fn milk(self, milk: Milk) -> Self
```

Milk not chosen is `Milk::Whole`. Oat and soya cost 40p more; whole and skimmed cost nothing extra.

**Any collection of syrups.** A caller might have syrups in an array, a `Vec`, or an iterator they've just filtered. Take any of them, as Spam filter's `count_flagged` took any collection of messages:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Syrup { Vanilla, Caramel, Hazelnut }

pub fn syrups(self, syrups: impl IntoIterator<Item = Syrup>) -> Self
```

Each syrup is 30p, and the same syrup twice counts twice. `syrups` adds to any syrups already chosen, so `.syrups([Syrup::Vanilla]).syrups([Syrup::Caramel])` is two syrups. The tests pass an array, a `Vec`, and `favourites.iter().copied()`.

`Order` keeps the milk and syrups too, and `price` adds them on: a large flat white with three shots, oat milk, vanilla and hazelnut is 580p.

Until the new items exist the tests stop with **E0432** "unresolved imports `l8_coffee_cart::Milk`, `l8_coffee_cart::Syrup`", and with **E0308** "mismatched types", "expected `String`, found `&str`", at each `.name("Sam")`. On the way you may meet E0308 again, as "expected `String`, found type parameter `impl Into<String>`", if you store the parameter as it comes: it isn't a `String` until you convert it.

<!-- stage: stretch2 -->
Some values are pointless to make and then drop. Race results met one: an iterator chain written on a line by itself does nothing, and the compiler warned "unused `Map` that must be used". That warning comes from the `#[must_use]` attribute, and you can put it on your own items. On a type, it makes the compiler warn wherever a value of that type is made and then thrown away; on a function, wherever the function's return value is. An optional message goes in the warning as a note:

```rust
#[must_use = "a stamp does nothing until it's pressed"]
pub struct Stamp { /* ... */ }

impl Ink {
    #[must_use = "this returns the mixed ink, and leaves the original alone"]
    pub fn mixed_with(self, other: Ink) -> Ink { /* ... */ }
}
```

The warning is the `unused_must_use` lint, a warning by default. `Result` is marked `#[must_use]` in the standard library, which is where "unused `Result` that must be used" came from in Tide gauge.

Add `#[must_use]` in two places in `src/lib.rs`:

- On `OrderBuilder`. A builder that is made and dropped without `build` is an order nobody took: `Order::builder().drink(Drink::Latte).name("Sam");` compiles, and does nothing. On a type, the attribute covers every method that returns one.
- On `Size::larger`, the starter's function that returns the next size up. Its result is the whole point of calling it: like `str::trim`, it doesn't change what it's called on.

`build` needs no attribute for the warning, since it returns a `Result`, which is `#[must_use]` already. You can still give it one, with a message saying why this result matters. A bare `#[must_use]` there adds nothing, and clippy says so: "this function has a `#[must_use]` attribute with no message, but returns a type already considered as `#[must_use]`" (the lint `clippy::double_must_use`).

This stage's tests are about `happy_hour`, which came with the starter. It's meant to make the drink a size larger than asked, and it doesn't. Don't hunt for the bug: once the attributes are on, the compiler points at it with a warning, "unused return value of `Size::larger` that must be used". The help under it suggests `let _ = ...`, which says "I meant to drop this" and silences the warning without fixing anything; the tests will still fail.

The last test in `tests/stretch2.rs` drops a builder and a larger size on purpose, each under `#[expect(unused_must_use)]`. That attribute tells the compiler a warning is expected on the line below it, and where none comes, it warns instead: "this lint expectation is unfulfilled". You'll see two of those until your attributes are on. You don't write `#[expect]` yourself here; Pet hotel, later in this level, is where you'll use it.

Two checks hold the stage:

- the tests;
- `cargo clippy --all-targets -- -D warnings`, over your whole crate and its tests, so any warning fails it: `unused_must_use` in your code, or an unfulfilled expectation in the test file.

<!-- stage: stretch3 -->
A caller can't add a trait to your type: the orphan rule says an `impl` must live in the crate that defines the trait or the one that defines the type, and they own neither. So the Rust API Guidelines ask a crate to implement the common traits eagerly, wherever they make sense. They also set naming conventions, which callers rely on to guess what a method costs. This stage does both.

**The traits.**

- `Order` derives `Debug`, `Clone` and `PartialEq`, so a caller can print one in a log, keep a copy, and compare two in a test.
- `Size` and `Milk` get `Default`: a regular, and whole milk, the same defaults the builder uses. An enum derives `Default` by marking one unit variant with `#[default]`:

  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
  pub enum Fit { Slim, #[default] Regular, Loose }
  ```

- `Drink` implements `Display`, writing its name as the board does: `espresso`, `americano`, `latte`, `cappuccino`, `flat white`, `mocha`.
- `Size` implements `Display` too, writing `small`, `regular` or `large`.
- `Order` implements `Display` as the ticket on the cup: its size, then its drink, then `for` and the name: `large flat white for Morgan`, `small espresso for Priya`.
- `Drink` implements `FromStr`, reading the names `Display` writes, in any mix of upper and lower case, so `"Flat White".parse::<Drink>()` is `Ok(Drink::FlatWhite)`. Anything else is an error that keeps the text it was given:

  ```rust
  #[derive(Debug, Clone, PartialEq, Eq)]
  pub struct UnknownDrink(pub String);

  impl FromStr for Drink {
      type Err = UnknownDrink;
      fn from_str(text: &str) -> Result<Self, Self::Err>
  }
  ```

  `"tea".parse::<Drink>()` is `Err(UnknownDrink(String::from("tea")))`.

**The names.** The guidelines' prefixes for conversions say what a method costs:

| Prefix | Cost | Ownership |
|---|---|---|
| `as_` | free | borrowed to borrowed |
| `to_` | expensive | borrowed to borrowed, borrowed to owned (for types that aren't `Copy`), owned to owned (for `Copy` types) |
| `into_` | varies | owned to owned (for types that aren't `Copy`) |

`str::as_bytes` is a free view of the same bytes; `str::to_lowercase` builds a new `String`; `String::into_bytes` gives up the `String` and hands back the `Vec<u8>` inside it. And a getter is named for what it gets, with no `get_`: `order.name()`, not `order.get_name()`. The starter's `name` is one. Add these:

```rust
impl Drink {
    pub fn as_str(&self) -> &'static str     // "flat white"
}

impl Order {
    pub fn drink(&self) -> Drink
    pub fn size(&self) -> Size
    pub fn shots(&self) -> u8
    pub fn milk(&self) -> Milk
    pub fn syrups(&self) -> &[Syrup]          // in the order they were added
    pub fn into_builder(self) -> OrderBuilder // the same order again, ready to change
}
```

`into_builder` is for "same again, but a regular": `order.into_builder().size(Size::Regular).build()`. It takes the order by value, so its name and syrups move into the builder without a copy. Two tests check the receivers by naming the methods' types as function pointers: `let as_str: fn(&Drink) -> &'static str = Drink::as_str;` and `let into_builder: fn(Order) -> OrderBuilder = Order::into_builder;`. A method that takes `&self` where the test says `Order` is **E0308** "mismatched types", "expected fn pointer, found fn item".

When the tests arrive, they stop with **E0432** "unresolved import `l8_coffee_cart::UnknownDrink`", with **E0277** "`Order` doesn't implement `Debug`", "the trait bound `Size: Default` is not satisfied" and "the trait bound `Drink: FromStr` is not satisfied", and **E0599** for each missing method. On the way you may meet **E0665** "`#[derive(Default)]` on enum with no `#[default]`".
