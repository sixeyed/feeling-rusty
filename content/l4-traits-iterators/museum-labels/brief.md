A small museum prints a label for everything it puts on display. Its label printer was written for one type, `Exhibit`, and someone has started generalising it: a display case should hold anything, and anything that can be printed should get a label. Partway through, the compiler started objecting. The method bodies are right; what's wrong is the `impl` lines around them, and a few impls that are missing or not allowed. The compiler errors are the exercise, so read each one to the end.

<!-- stage: core -->
In Hire shop, `Fleet<T>` had two `impl` blocks: one for any `T`, and one `where T: Hire` for the methods that needed it. `Case<T>` is split the same way, and goes a step further: it implements a standard trait, `Display`, but only for some `T`.

`src/lib.rs` has these items. Fix it so it compiles with them:

```rust
pub struct Exhibit { pub name: String, pub year: u32 }   // displays as `Brass sextant (1790)`
impl Exhibit { pub fn new(name: &str, year: u32) -> Exhibit }
pub struct Coin { pub pence: u32, pub year: u32 }        // displays as `2p coin (1797)`
pub struct Case<T>                                       // a title and a Vec<T>, both private

impl<T> Case<T> {
    pub fn new(title: &str) -> Case<T>
    pub fn add(&mut self, item: T)
    pub fn count(&self) -> usize
}

impl<T: fmt::Display> Case<T> {
    pub fn labels(&self) -> Vec<String>   // each item's display text, in order
}

impl<T: fmt::Display> fmt::Display for Case<T>   // `Navigation [Brass sextant (1790); Ship's compass (1820)]`
```

The `<T>` straight after `impl` declares the type parameter for the whole block, as the `<T>` in `fn name<T>(...)` does for a function; the `T` in `Case<T>` then uses it. `impl<T> Case<T>` reads "for any type `T`, here are some methods of `Case<T>`". Without the first `<T>`, `T` is just a name nobody has defined.

The last line implements a trait for a generic type. It reads "for any `T` that is `Display`, `Case<T>` is `Display` too", and its shape is:

```rust
impl<T: fmt::Display> fmt::Display for Case<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // the body that's already there
    }
}
```

One block covers a `Case<Exhibit>`, a `Case<Coin>`, and even a `Case<Case<Exhibit>>`, since a case of exhibits is itself something that displays.

The first build reports five errors:

- **E0425** "cannot find type `T` in this scope", three times: at `impl Case<T>`, and at the `T`s in `new` and `add`. The help, "you might be missing a type parameter", says where it goes. Fix these first.
- **E0599** "the method `to_string` exists for reference `&T`, but its trait bounds were not satisfied", in `labels`. `to_string` comes from the `ToString` trait, which the standard library gives every type that implements `Display` (you met that in Hire shop), and the notes say so: "`T: std::fmt::Display` which is required by `T: ToString`". A `T` with no bound has neither. The help suggests the bound `T: ToString`. That would compile, but `Display` is what the case means, and it's the bound the next error needs too.
- **E0277** "`T` doesn't implement `std::fmt::Display`", at `{item}` in `fmt`. The note "required for `&T` to implement `std::fmt::Display`" is there because `item` is a `&T`: a reference displays when the value it points at does.

Leave the first block with no bound. The tests keep a type that can't be displayed at all in a case, and count it.

Once the library compiles there are three more, all in `tests/core.rs` and all **E0599**: "`Coin` doesn't implement `std::fmt::Display`", "the method `labels` exists for struct `Case<Coin>`, but its trait bounds were not satisfied", and "`Case<Coin>` doesn't implement `std::fmt::Display`". The middle one is your bound doing its job: `labels` exists for a `Case<T>`, but only when `T` is `Display`, and the note says exactly what's missing, "`Coin: std::fmt::Display`". One impl fixes all three. Write `Display` for `Coin` where the comment says: the value in pence, then `p coin`, then the year in brackets.

```rust
let mut case = Case::new("Navigation");
case.add(Exhibit::new("Brass sextant", 1790));
case.add(Exhibit::new("Ship's compass", 1820));
case.count()        // 2
case.labels()       // ["Brass sextant (1790)", "Ship's compass (1820)"]
case.to_string()    // "Navigation [Brass sextant (1790); Ship's compass (1820)]"
Coin { pence: 2, year: 1797 }.to_string()   // "2p coin (1797)"
```

The tests also put a type of their own, which `lib.rs` has never seen, in a case, and ask for its labels.

<!-- stage: stretch1 -->
Now the printed labels. Add this to `lib.rs`:

```rust
pub mod stretch1;
```

The crate stops compiling, core tests included, until `src/stretch1.rs` is fixed. It has a trait, `Label`, whose one method has a default body: a label is the item's display text in capitals. `impl Label for Exhibit {}` is an empty block: `Exhibit` takes the default as it is. There's also a new type, `Specimen`, for the natural history room, and a generic impl that gives a case a label when its items have one:

```rust
pub trait Label {
    fn label(&self) -> String    // default: self.to_string() in capitals
}

pub struct Specimen { pub name: String, pub place: String }   // displays as `Ammonite, found at Lyme Regis`
impl Specimen { pub fn new(name: &str, place: &str) -> Specimen }

impl Label for Exhibit {}
impl Label for Specimen {}
impl<T: Label> Label for Case<T> {}
```

The first build has one error, **E0599** "the method `to_string` exists for reference `&Self`, but its trait bounds were not satisfied", in `label`. In a trait, `Self` is whichever type is implementing it, and so far the trait promises nothing about that type. The default needs every `Label` to be `Display`, so say so in the trait's header:

```rust
pub trait Label: fmt::Display {
    // label, as it is
}
```

That makes `Display` a *supertrait* of `Label`: a type can only implement `Label` if it implements `Display` as well. In return, wherever a type is known to be `Label`, it's known to be `Display` too, so the default can call `to_string`.

The help suggests `pub trait Label: ToString`. Don't take it: `impl<T: Label> Label for Case<T>` needs the items to be `Display`, because that's what `Case`'s own `Display` asks for, and `ToString` doesn't promise it. Another route the compiler would accept is `where Self: fmt::Display` on the `label` method alone, but then `Label` itself promises nothing, and the tests have a function `fn shown<T: Label>(item: &T)` that formats `{item}`. The warning "unused import: `std::fmt`" goes once the header uses `fmt::Display`.

With the supertrait in place, the next build has **E0277** "`Specimen` doesn't implement `std::fmt::Display`", at `impl Label for Specimen {}`, and the note "required by a bound in `Label`" points at the `fmt::Display` you just wrote. The supertrait is doing its job. Don't remove the `impl Label`: write `Display` for `Specimen` where the comment says, as the name, `, found at `, and the place.

`impl<T: Label> Label for Case<T> {}` needs no change. To be `Label`, `Case<T>` has to be `Display`; that needs `T: Display`; and `T: Label` now promises it.

```rust
Exhibit::new("Brass sextant", 1790).label()               // "BRASS SEXTANT (1790)"
Specimen::new("Ammonite", "Lyme Regis").to_string()       // "Ammonite, found at Lyme Regis"
Specimen::new("Ammonite", "Lyme Regis").label()           // "AMMONITE, FOUND AT LYME REGIS"
case.label()    // "NAVIGATION [BRASS SEXTANT (1790); SHIP'S COMPASS (1820)]"
```

<!-- stage: stretch2 -->
Add the next module to `lib.rs`:

```rust
pub mod stretch2;
```

`src/stretch2.rs` is the gallery guide: how many exhibits a gallery has, then one on each line. Someone has written it as `impl fmt::Display for Vec<Exhibit>`, and the first build has one error:

- **E0117** "only traits defined in the current crate can be implemented for types defined outside of the crate", with the label "`Vec` is not defined in the current crate".

This is the *orphan rule*. An `impl` is only allowed if the trait or a type in the `impl` line belongs to your crate. `Display` is the standard library's, and so is `Vec`. The `Exhibit` inside it doesn't count: `Vec<Exhibit>` is still a `Vec`. The first note, "impl doesn't have any local type before any uncovered type parameters", is the rule's full wording for impls with type parameters like `impl<T>`. This impl has none, so it comes down to "no local type", where *local* means defined in this crate. The last note gives the way out: "define and implement a trait or new type instead".

You made new types in Kitchen scales: a tuple struct with one field, like `Grams(pub u32)`, is a type of your own wrapped round another. Add one for the gallery and implement `Display` for it instead:

```rust
pub struct Gallery(pub Vec<Exhibit>);

impl fmt::Display for Gallery {
    // the body that's already there
}
```

With the impl line changed, the body has three errors: **E0599** "no method named `len` found for reference `&Gallery`", twice, and **E0277** "`&Gallery` is not an iterator". `self` is a `&Gallery` now, not a list. Change the line that sets `exhibits` so it borrows the `Vec` inside. A type alias, `type Gallery = Vec<Exhibit>;`, isn't a way round: it's another name for the same `Vec`, and you get E0117 again.

The rule is about whose trait and whose type, and it only refuses one of the four combinations:

| | your type | another crate's type |
|---|---|---|
| **your trait** | allowed | allowed |
| **another crate's trait** | allowed: `Display for Gallery` | E0117: `Display for Vec<Exhibit>` |

The museum's signs are plain `String`s, like `"Please do not touch"`, and they need labels too. `String` isn't yours, but `Label` is, so this is allowed. Write it where the comment at the bottom of the file says:

```rust
impl Label for String {}
```

Until it's there, the tests stop with **E0599** "no method named `label` found for struct `String`" and **E0277** "the trait bound `String: Label` is not satisfied", and the build warns "unused import: `crate::stretch1::Label`".

```rust
Gallery(vec![Exhibit::new("Brass sextant", 1790), Exhibit::new("Ship's compass", 1820)]).to_string()
// "2 exhibits\n- Brass sextant (1790)\n- Ship's compass (1820)"
Gallery(vec![Exhibit::new("Carriage clock", 1880)]).to_string()   // "1 exhibit\n- Carriage clock (1880)"
Gallery(Vec::new()).to_string()                                    // "0 exhibits"
String::from("Please do not touch").label()                        // "PLEASE DO NOT TOUCH"
```

<!-- stage: stretch3 -->
Every `impl Label` so far has been an empty block on a type that's already `Display`. Each new kind of thing the museum prints needs another. Add the last module to `lib.rs`:

```rust
pub mod stretch3;
```

`src/stretch3.rs` holds one impl, and it covers every type at once:

```rust
impl<T: fmt::Display> Label for T {}
```

It reads "for every type `T` that is `Display`, `T` is `Label`". An impl for every type that meets a bound, rather than for one named type, is a *blanket impl*. You've been relying on two from the standard library: `ToString` for every `Display` type, which is where `label`'s `self.to_string()` comes from, and in Paint mixer, `Into` for every pair with a `From`. This one is allowed by the orphan rule because `Label` is your trait, so it can reach `String`, `u32` and types from other crates.

The first build has **E0119** "conflicting implementations of trait `Label` for type `Exhibit`". It points at the blanket impl, and "first implementation here" points at `impl Label for Exhibit {}`. `Exhibit` is `Display`, so the blanket impl covers it already, and a type can only have one impl of a trait, even when both would do the same thing.

The compiler reports the conflicts one at a time. Fix each by deleting the hand-written impl, which the blanket impl makes redundant, and build again. There are four, in this order:

1. `impl Label for Exhibit {}`, in `stretch1.rs`
2. `impl Label for Specimen {}`, in `stretch1.rs`
3. `impl<T: Label> Label for Case<T> {}`, in `stretch1.rs`, reported as "for type `Case<_>`". `_` stands for some type: any case of `Display` items is covered by both impls.
4. `impl Label for String {}`, in `stretch2.rs`

Then remove the imports the compiler warns are unused. Keep the blanket impl: the tests give a `Fossil` of their own a `Display` impl and no `impl Label`, and ask for its label, and for the labels of coins, galleries and numbers, none of which has an impl of its own.

```rust
Coin { pence: 2, year: 1797 }.label()                          // "2P COIN (1797)"
Gallery(vec![Exhibit::new("Carriage clock", 1880)]).label()     // "1 EXHIBIT\n- CARRIAGE CLOCK (1880)"
1851_u32.label()                                                // "1851"
Exhibit::new("Brass sextant", 1790).label()                     // "BRASS SEXTANT (1790)", as before
```
