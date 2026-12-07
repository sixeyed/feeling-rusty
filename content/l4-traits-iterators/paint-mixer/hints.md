<!-- stage: core -->
Every error here is a conversion the code uses but nobody wrote, or one written from the wrong end. For each, ask: what is being converted into what, and which side of `From` / `Into` does the caller need?

---

`impl From<A> for B` has one method, `fn from(value: A) -> Self`. Writing it gives `A` an `.into()` that makes a `B`, through the `Into` the standard library gives you for free. The reverse isn't true: an `impl Into` gives no `B::from`. `.into()` also needs to know its target type, from a `let` annotation, a parameter type or a return type; a generic parameter like `mix`'s `B` doesn't count.

---

At the comment below `Rgb`, add the `From` impl for the tuple; its `from` takes the tuple apart into its three channels and builds an `Rgb`. In `tint`, give `white` a type annotation. The packing impl is written from the wrong end: the brief's list shows which type it belongs on, and its method becomes `from`, which takes the colour as a parameter instead of `self`, so use that parameter in the body.

<!-- stage: stretch1 -->
`from_till` is fine. It asks for a fallible conversion from `u32` to `Rgb`, with `OutOfRange` as the error, and none exists. The compiler's notes mention `From<u32>` because it found the one route to a `TryFrom` that's already in the standard library.

---

`TryFrom` has two parts: `type Error = ...;` names the error type, and `fn try_from(value: u32) -> Result<Self, Self::Error>` does the work. Inside, `>>` shifts a number right by that many bits, and `as u8` keeps the lowest 8 bits of a bigger integer, which is one channel.

---

Where `stretch1.rs` says the conversion goes, write `impl TryFrom<u32> for Rgb` with `type Error = OutOfRange;`. `try_from` has two jobs, in this order: turn away a code above `LARGEST_CODE`, with the code inside the error, then unpack the three channels. Each channel is a shift and a cast: red is the one the brief shows, and green and blue sit lower down.

<!-- stage: stretch2 -->
Two jobs: teach `Rgb` to come from text, and teach `OrderError` to come from the two errors `read_order` can meet. `read_order` already says what it needs; the error messages name the missing traits.

---

`FromStr` has `type Err` and `fn from_str(s: &str) -> Result<Self, Self::Err>`. `strip_prefix('#')` gives `Some` of the rest or `None`, and `ok_or` plus `?` turns that into the `MissingHash` case. Loop over `chars()` for the digit check, use `len()` for the length once you know every character is an ASCII hex digit, then slice with byte ranges. `?` converts an error by calling `From::from` on it, so each error type `read_order` meets needs an `impl From<ThatError> for OrderError`, which wraps it in the right variant.

---

Put the `FromStr` impl and both `From` impls above `read_order`, with `use std::str::FromStr;` at the top; `ParseIntError` is already imported. `from_str` takes the brief's three rules in the brief's order, and each one that fails leaves the function at once with its own variant; nothing is sliced or read as a number until all three have passed. Each `From` impl's `from` wraps its argument in the `OrderError` variant made to hold it.

<!-- stage: stretch3 -->
Read the help under each E0599: a type parameter has no methods until a bound gives it some. Then look at what `HashMap::get` is really asking for. It isn't a `&Name`, whatever the error says; it's anything a `Name` can lend.

---

`AsRef<str>` is the bound for "anything that can lend a `&str`", and its method is `fn as_ref(&self) -> &str`. `Borrow<str>` has the same shape, `fn borrow(&self) -> &str`, and it's what `HashMap::get` uses to compare a `&str` with the `Name` keys. Both are implemented for `Name` by handing out a reference to the `String` inside.

---

Add `: AsRef<str>` to the `N` of `Name::new`, `tin_label` and `Chart::add`. Below the `impl Name` block, add `impl AsRef<str> for Name` and `impl Borrow<str> for Name` (with `use std::borrow::Borrow;`), each lending out the `String` inside the newtype as a `&str`. Leave `Chart::get` as it is.
