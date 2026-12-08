A paint shop mixes colours to order. Its mixing machine thinks in `Rgb` colours, three channels of 0 to 255, but colours reach it in all sorts of shapes: tuples in code, packed numbers from the old till, hex text typed in at the order desk, names from the colour chart. Someone wrote the shop's code as if every one of those already converted into an `Rgb`, with `.into()`, `.parse()` and `?` all over it. None of the conversions exist yet, so nothing compiles. The function bodies are right; your job is to write the conversions they rely on. The compiler errors are the exercise, so read each one to the end.

<!-- stage: core -->
You've been calling conversion traits since Level 1. `String::from("Moss")` is the `From` trait, and so is `u32::from(byte)`. Each conversion is an `impl From<A> for B`: a `B` can be made from an `A`. In Hire shop you wrote `impl Hire for Drill`; a trait with a type in angle brackets works the same way, and the type you convert from goes in the brackets:

```rust
impl From<(u8, u8, u8)> for Rgb {
    fn from(channels: (u8, u8, u8)) -> Self {
        // build the Rgb from red, green and blue
    }
}
```

The other half comes free. The standard library implements `Into` for every pair that has a `From`, so once that block exists, `(255, 136, 0).into()` turns a tuple into an `Rgb` too. Write the `From` side and use either. `mix` takes anything that converts into an `Rgb`, with the bound `A: Into<Rgb>`, so a tuple or an `Rgb` will do.

Fix `src/lib.rs` so it compiles with these items. The function bodies are right, apart from one `let` in `tint`, and the packing impl is written from the wrong end:

```rust
pub struct Rgb { pub r: u8, pub g: u8, pub b: u8 }   // derives Debug, Clone, Copy, PartialEq, Eq

impl From<(u8, u8, u8)> for Rgb      // (red, green, blue)
impl From<Rgb> for u32               // the packed code 0xRRGGBB

pub fn mix<A, B>(a: A, b: B) -> Rgb where A: Into<Rgb>, B: Into<Rgb>
pub fn shade(base: Rgb) -> Rgb
pub fn tint(base: Rgb) -> Rgb
pub fn machine_code(colour: Rgb) -> u32
```

The first build reports two errors:

- **E0277** "the trait bound `Rgb: From<({integer}, {integer}, {integer})>` is not satisfied", in `shade`, with the note "required for `({integer}, {integer}, {integer})` to implement `Into<Rgb>`". `{integer}` is a number literal whose exact type isn't settled yet. The note is the free `Into` at work: a tuple has `Into<Rgb>` exactly when `Rgb` has `From` for that tuple.
- **E0283** "type annotations needed", in `tint`. `.into()` can produce any type with a matching `From`, and `mix` accepts any `B` that converts into an `Rgb`, so nothing says what `white` is meant to be. The note mentions `From<(i32, i32, i32)>` because a number literal with nothing to decide its type is an `i32`. Fix it by saying what you want, not by changing `mix`.

Once the library compiles there's one more, in `tests/core.rs`: **E0277** "the trait bound `u32: From<Rgb>` is not satisfied". The starter packs colours with `impl Into<u32> for Rgb`. That gives `.into()` but not `u32::from`, because the free conversion only runs from `From` to `Into`. Turn it into an `impl From<Rgb> for u32`. Keep both and you get E0119, "conflicting implementations of trait `Into<u32>` for type `Rgb`": the free one and yours.

```rust
let orange: Rgb = (255, 136, 0).into();    // Rgb { r: 255, g: 136, b: 0 }
Rgb::from((255, 136, 0))                   // the same
mix((255, 0, 0), Rgb { r: 0, g: 0, b: 255 })   // Rgb { r: 127, g: 0, b: 127 }: each channel averaged, rounding down
shade(Rgb::from((200, 100, 50)))           // (100, 50, 25): mixed with black
tint(Rgb::from((200, 100, 50)))            // (227, 177, 152): mixed with white
u32::from(orange)                          // 0xff8800, and `let code: u32 = orange.into();` too
```

<!-- stage: stretch1 -->
The old till saved each colour as a packed code in a `u32`. Going from an `Rgb` to a `u32` always works, but not every `u32` is a colour: anything above `0xffffff` has nowhere to go. A conversion that can fail is `TryFrom`, and its method returns a `Result`.

Add this to `lib.rs`:

```rust
pub mod stretch1;
```

The crate stops compiling, core tests included, until `src/stretch1.rs` is fixed. It has `LARGEST_CODE` (`0xffffff`), an error type `OutOfRange(pub u32)` that holds the bad code, and `from_till`, which converts a list of codes with `try_into()?`. Leave `from_till` as it is, and write the conversion it needs where the comment says:

```rust
impl TryFrom<u32> for Rgb {
    type Error = OutOfRange;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        // OutOfRange for anything over LARGEST_CODE, otherwise the colour
    }
}
```

`type Error = OutOfRange;` is new. Some traits leave a type for you to name, as well as methods for you to write. `TryFrom` can't know what your conversion's error looks like, so it asks, and `Self::Error` in the signature means "whatever this impl named". Unpacking is the reverse of packing: `code >> 16` moves the red byte down to the bottom, and `as u8` keeps only the bottom byte.

You'll meet two errors about the one missing impl:

- **E0277** "the trait bound `Rgb: TryFrom<u32>` is not satisfied", with the help "the trait `From<u32>` is not implemented for `Rgb`" and the notes "required for `u32` to implement `Into<Rgb>`" and "required for `Rgb` to implement `TryFrom<u32>`".
- **E0271** "type mismatch resolving `<Rgb as TryFrom<u32>>::Error == OutOfRange`", "expected `OutOfRange`, found `!`".

Both come from another free conversion. Every `From` is also a `TryFrom` that can't fail, so the compiler goes looking for a `From<u32>`. That free `TryFrom`'s error type is `Infallible`, which this compiler writes as `!`: a type with no values at all, because that error can never happen. Don't write a `From<u32>`; a code over `0xffffff` has no right answer. Write the `TryFrom` and both errors go.

`TryFrom` gives you `TryInto` the same way `From` gives you `Into`, and the tests use both.

```rust
Rgb::try_from(0xff8800)        // Ok(Rgb { r: 255, g: 136, b: 0 })
Rgb::try_from(0x1000000)       // Err(OutOfRange(0x1000000))
let colour: Result<Rgb, OutOfRange> = code.try_into();
from_till(&[0xff0000, 0x2000000, 0x3000000])   // Err(OutOfRange(0x2000000)): the first bad code
```

<!-- stage: stretch2 -->
Add the next module to `lib.rs`:

```rust
pub mod stretch2;
```

`src/stretch2.rs` is the order desk, where colours are typed in as hex text and orders as lines like `#ff8800 5`, five litres of orange. `.parse()` works for any type that implements `std::str::FromStr`, which is how `"5".parse::<u32>()` has worked since Level 1. Like `TryFrom`, it asks you to name the error type, which it calls `Err`:

```rust
use std::str::FromStr;

impl FromStr for Rgb {
    type Err = ParseColourError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // check the text and build the colour
    }
}
```

The text is `#` and then six hex digits, two for each of red, green and blue, in either case. Check it in this order, and return the first error you find:

1. No `#` at the start is `MissingHash`.
2. Any character after the `#` that isn't a hex digit is `BadDigit`, holding the first one. `char::is_ascii_hexdigit` tells you.
3. Anything but six digits is `WrongLength`, holding how many there are.

Then `u8::from_str_radix(pair, 16)` reads two hex digits into a `u8`; slice each pair out with `&digits[0..2]` and so on. It returns a `Result`, but after the checks it can't fail, so `expect` with a message is fair: if it ever fails, your checks have a bug. Check the digits yourself rather than relying on its error, because `from_str_radix` accepts a `+` sign.

Then there's `read_order`, which ships complete. Leave it as it is. It uses `?` on two `parse` calls with different error types, and returns an `OrderError`:

```rust
pub enum OrderError {
    Colour(ParseColourError),
    Litres(std::num::ParseIntError),   // the error from parsing a u32
}
```

In Signal box, `?` couldn't turn an `UnknownCode` into a `BadByte`, so you converted it by hand. Here's why it couldn't, and the fix: `?` calls `From::from` on the error before it returns it. Implement `From<ParseColourError> for OrderError` and `From<ParseIntError> for OrderError`, and `?` does the conversion itself.

The errors, in order:

- **E0277** "the trait bound `Rgb: FromStr` is not satisfied", and **E0277** "`?` couldn't convert the error to `OrderError`" on the litres line, labelled "the trait `From<ParseIntError>` is not implemented for `OrderError`".
- With `FromStr` written, the same "`?` couldn't convert" error on the colour line, for `From<ParseColourError>`.

```rust
"#ff8800".parse::<Rgb>()      // Ok(Rgb { r: 255, g: 136, b: 0 })
Rgb::from_str("#FF8800")      // the same; needs `use std::str::FromStr;`
"ff8800".parse::<Rgb>()       // Err(ParseColourError::MissingHash)
"#ff88zz".parse::<Rgb>()      // Err(ParseColourError::BadDigit('z'))
"#f80".parse::<Rgb>()         // Err(ParseColourError::WrongLength(3))
OrderError::from(ParseColourError::MissingHash)   // OrderError::Colour(ParseColourError::MissingHash)
read_order("#ff8800 5")       // Ok(Tin { colour: Rgb { r: 255, g: 136, b: 0 }, litres: 5 })
read_order("#ff8800 five")    // Err(OrderError::Litres(..)), holding the ParseIntError
```

<!-- stage: stretch3 -->
Add the last module to `lib.rs`:

```rust
pub mod stretch3;
```

`src/stretch3.rs` is the colour chart. A colour's name is a `Name`, a newtype around a `String`, and the chart is a `HashMap<Name, Rgb>`. Two more standard traits make names easy to work with.

`AsRef<str>` means "can lend you a `&str`", through one method, `as_ref`. `&str`, `String` and many other types already implement it, so a function that takes `N: AsRef<str>` accepts any of them, and calls `name.as_ref()` to get the `&str`. In the starter, `Name::new`, `tin_label` and `Chart::add` take a bare `<N>`. The first two call `as_ref`, so they get **E0599** "no method named `as_ref` found for type parameter `N` in the current scope". The help suggests `AsRef</* T */>`; fill in `str`. Once `Name::new` has its bound, `Chart::add`, which passes its `name` on to `Name::new`, gets **E0277** "the trait bound `N: AsRef<str>` is not satisfied": a bound is a promise the caller has to keep, and `add` hasn't promised anything about its `N` yet.

The same build has an error in `Chart::get`: **E0308** "mismatched types", "expected `&Name`, found `&str`", at `self.colours.get(name)`. A map's `get` takes a reference to anything the key type can *borrow* as, through the trait `std::borrow::Borrow`. That's why a `HashMap<String, _>` can be looked up with a `&str`: `String` implements `Borrow<str>`. `Name` only borrows as itself, so `get` wants a `&Name`. Don't change `get`; lend the `str` out:

```rust
use std::borrow::Borrow;

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        // the text inside
    }
}
```

`Borrow` comes with a promise that `AsRef` doesn't make: comparing, ordering or hashing the `&str`s that `Name`s lend must give the same answers as comparing, ordering or hashing the `Name`s themselves. The map relies on that to find a key from a `&str`. The derived `PartialEq`, `Eq` and `Hash` on a newtype with one field just use the field's, so `Name` keeps the promise.

Last, the tests pass a `Name` to `tin_label` and to a function of their own that takes `T: AsRef<str>`. That's **E0277** "the trait bound `Name: AsRef<str>` is not satisfied", and one test calls `name.as_ref()` directly, which is **E0599** "no method named `as_ref` found for struct `Name`". So `Name` needs an `impl AsRef<str>` too, with the same shape as the `Borrow` one.

```rust
pub struct Name(String);   // derives Debug, Clone, PartialEq, Eq, Hash
impl Name { pub fn new<N: AsRef<str>>(name: N) -> Name }   // trims spaces from both ends
pub fn tin_label<N: AsRef<str>>(name: N) -> String         // tin_label("Moss") is "MOSS"

impl Chart {
    pub fn new() -> Chart
    pub fn add<N: AsRef<str>>(&mut self, name: N, colour: Rgb)
    pub fn get(&self, name: &str) -> Option<Rgb>
}

chart.add(String::from("Moss"), Rgb::from((90, 110, 60)));
chart.get("Moss")                      // Some(Rgb { r: 90, g: 110, b: 60 })
colours.get("Moss")                    // on a HashMap<Name, Rgb>: needs Borrow<str>
tin_label(&Name::new(" Sunset Orange "))   // "SUNSET ORANGE"
```
