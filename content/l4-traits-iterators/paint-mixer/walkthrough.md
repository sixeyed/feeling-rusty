<!-- stage: core -->
`From` and `Into` are one conversion seen from its two ends. `From` is the one you implement; `Into` comes from a blanket impl in the standard library, `impl<T, U> Into<U> for T where U: From<T>`, which says: whenever a `U` can be made from a `T`, a `T` can be turned into a `U`. A blanket impl is an `impl` for every type that meets a bound, rather than for one named type.

```rust
impl From<(u8, u8, u8)> for Rgb {
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Rgb { r, g, b }
    }
}

impl From<Rgb> for u32 {
    fn from(colour: Rgb) -> Self {
        (u32::from(colour.r) << 16) | (u32::from(colour.g) << 8) | u32::from(colour.b)
    }
}

pub fn tint(base: Rgb) -> Rgb {
    let white: Rgb = (255, 255, 255).into();
    mix(base, white)
}
```

The parameter `(r, g, b): (u8, u8, u8)` takes the tuple apart in the signature, the same way a `let (r, g, b) = channels;` would. `channels.0`, `.1` and `.2` work too.

That's why the first E0277 talked about `Into<Rgb>` but asked for `From`: `mix`'s bound is `B: Into<Rgb>`, and the only way a tuple gets that `Into` is through the blanket impl. It also explains the error in the tests. The starter's `impl Into<u32> for Rgb` gave colours an `.into()`, but `u32::from(colour)` needs a `From`, and nothing produces `From` from `Into`. Writing `From` gets you both, which is why it's the one to write. Clippy says so too, with `from_over_into`. Keeping the old `Into` alongside the new `From` is E0119: the blanket impl already covers that pair, so yours would be a second one.

The E0283 is about `.into()` itself. It's generic in what it returns, so it needs to know the target. A `let` annotation, a function's return type (as in `machine_code`) or a concrete parameter type tells it. `mix`'s parameter is a generic `B` that accepts many types, so it doesn't. `mix(base, (255, 255, 255))` with no `white` at all would work as well.

`From` is for conversions that can't fail and lose nothing: every tuple of three `u8`s is a colour. `u32::from(colour.r)` is one too; an `as u32` cast would give the same answer here, but `as` will also cut a big number down without telling you, and `from` only exists where nothing can be lost.

<!-- stage: stretch1 -->
`TryFrom` is `From` for conversions that can fail. Its method returns a `Result`, and the trait asks you to name the error type with `type Error`. That's an *associated type*: a type the trait leaves for each impl to fill in, just as it leaves the method body. `Self::Error` in the signature then means "the error type this impl chose".

```rust
impl TryFrom<u32> for Rgb {
    type Error = OutOfRange;

    fn try_from(code: u32) -> Result<Self, Self::Error> {
        if code > LARGEST_CODE {
            return Err(OutOfRange(code));
        }
        Ok(Rgb {
            r: (code >> 16) as u8,
            g: (code >> 8) as u8,
            b: code as u8,
        })
    }
}
```

`code >> 16` drops the bottom 16 bits, leaving red at the bottom; `as u8` then keeps just the lowest 8 bits. Here the `as` cut is the point: green's `code >> 8` still has red above it, and the cast throws that away. The range check has to come first, or `0x1ff8800` would quietly come out as orange.

The errors you started with came from another blanket impl: `impl<T, U> TryFrom<U> for T where U: Into<T>`, with `type Error = Infallible`. Any conversion that can't fail is also a `TryFrom`, with an error type that has no values, because it can never happen. With no `TryFrom<u32>` of your own, that impl was the compiler's only lead, so it asked for `From<u32>`, and its error type, `!`, clashed with the `OutOfRange` that `from_till` returns.

The plausible wrong fix is to give it what it asked for: `impl From<u32> for Rgb`, keeping the bottom 24 bits. That clears the E0277 but not the E0271: the free `TryFrom` still has `!` as its error, not the `OutOfRange` that `from_till` returns, and the tests expect an `OutOfRange` too. It's wrong anyway: `0x1ff8800` isn't orange, it's a corrupt code, and the till should hear about it. If a conversion can fail, make it `TryFrom` and say how.

`TryInto` comes from `TryFrom` the way `Into` comes from `From`, which is why `from_till` can write `(*code).try_into()?` with nothing more from you. Both are in the prelude since the 2021 edition, so neither needs a `use`.

<!-- stage: stretch2 -->
`FromStr` is the trait behind `str::parse`. `"#ff8800".parse::<Rgb>()` calls `Rgb::from_str("#ff8800")`, and `type Err` is its associated error type, like `TryFrom`'s `Error` under a different name.

```rust
impl FromStr for Rgb {
    type Err = ParseColourError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let digits = s.strip_prefix('#').ok_or(ParseColourError::MissingHash)?;
        for c in digits.chars() {
            if !c.is_ascii_hexdigit() {
                return Err(ParseColourError::BadDigit(c));
            }
        }
        if digits.len() != 6 {
            return Err(ParseColourError::WrongLength(digits.len()));
        }
        Ok(Rgb {
            r: channel(&digits[0..2]),
            g: channel(&digits[2..4]),
            b: channel(&digits[4..6]),
        })
    }
}

fn channel(pair: &str) -> u8 {
    u8::from_str_radix(pair, 16).expect("two hex digits")
}

impl From<ParseColourError> for OrderError {
    fn from(error: ParseColourError) -> Self {
        OrderError::Colour(error)
    }
}

impl From<ParseIntError> for OrderError {
    fn from(error: ParseIntError) -> Self {
        OrderError::Litres(error)
    }
}
```

The order of the checks matters. Once every character is an ASCII hex digit, `len()`, which counts bytes, is the number of digits, and slicing at bytes 2 and 4 can't land inside a character. Check only the length before slicing, and `"#ff€8"`, which is six bytes long, panics at `[2..4]`, because byte 4 is inside the `€`. It also makes `from_str_radix` safe to `expect`: an `Err` there would mean the checks are wrong, which is a bug, and as in Signal box, bugs panic.

Now the `?`. In Signal box the compiler said "`?` couldn't convert the error to `BadByte`", and you converted by hand with a `match` or `map_err`. `?` on an `Err(e)` returns `Err(From::from(e))`, so it converts any error that has a `From` into your function's error type. There was no `From<UnknownCode> for BadByte`, so it couldn't. Here there is, so `read_order` needs no `map_err` at all, and every function that returns an `OrderError` gets the same conversions.

The `From` way suits errors that just wrap another one. When the new error needs information the old one doesn't have, like Signal box's byte position, a `From` impl can't supply it, and `map_err` with a closure is still the tool.

<!-- stage: stretch3 -->
`AsRef<str>` and `Borrow<str>` have the same shape, a method that lends a `&str`, but they promise different things.

```rust
impl Name {
    pub fn new<N: AsRef<str>>(name: N) -> Name {
        Name(name.as_ref().trim().to_string())
    }
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        &self.0
    }
}

pub fn tin_label<N: AsRef<str>>(name: N) -> String {
    name.as_ref().to_uppercase()
}

impl Chart {
    pub fn add<N: AsRef<str>>(&mut self, name: N, colour: Rgb) {
        self.colours.insert(Name::new(name), colour);
    }

    // new and get are unchanged.
}
```

`AsRef<str>` only says "I can lend you a `&str`". It's the bound for functions that just want to read text and don't mind what it arrives in. `&str` and `String` implement it in the standard library, and once `Name` does, `&Name` does too, through a blanket impl for references. So `tin_label("Moss")`, `tin_label(String::from("Moss"))` and `tin_label(&name)` all work. Taking `&str` instead would turn away `String` and `Name` arguments with E0308, and taking `String` would make every caller allocate one.

`Borrow<str>` says more: the `&str` *stands for* the `Name`. Its documentation requires `Eq`, `Ord` and `Hash` to give the same answers on the borrowed form as on the owner. `HashMap::get` relies on that: it hashes the `&str` you pass, looks in that bucket, and compares with each key's `borrow()`. If `Name` compared names ignoring case but hashed them as written, a lookup with the `&str` would hash differently from the key and miss it. That would be a fine `AsRef` and a broken `Borrow`. Derived `Hash` and `PartialEq` on a one-field newtype use just the field's, so the promise holds.

`HashMap::get`'s signature is `fn get<Q: ?Sized>(&self, k: &Q) -> Option<&V> where K: Borrow<Q>, Q: Hash + Eq`. The `?Sized` lets `Q` be `str`, a type with no fixed size, which you only ever handle through a reference; you don't need to write it yourself here. Without your impl, the only `Q` a `Name` borrows as is `Name`, hence "expected `&Name`". Rebuilding a `Name` from the `&str` in `get` would compile, but it allocates a `String` for every lookup, and the tests' own map would still refuse a `&str`.
