<!-- stage: core -->
A generic `impl` block has two `T`s with different jobs. The one after `impl` declares a type parameter; the one in `Case<T>` uses it. `impl Case<T>` only uses one, so the compiler goes looking for a type called `T` and finds none.

```rust
impl<T> Case<T> {
    pub fn new(title: &str) -> Case<T> { /* unchanged */ }
    pub fn add(&mut self, item: T) { /* unchanged */ }
    pub fn count(&self) -> usize { /* unchanged */ }
}

impl<T: fmt::Display> Case<T> {
    pub fn labels(&self) -> Vec<String> { /* unchanged */ }
}

impl<T: fmt::Display> fmt::Display for Case<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { /* unchanged */ }
}

impl fmt::Display for Coin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}p coin ({})", self.pence, self.year)
    }
}
```

The bound on a block decides which `Case`s get its methods. A `Case<PackingCrate>` has `new`, `add` and `count`, and no `labels` at all: calling it is the "exists ... but its trait bounds were not satisfied" error you saw for `Case<Coin>`. Hire shop's `Fleet` did this with methods. The new part is the last block, which does it with a trait: `Case<T>` implements `Display` exactly when `T` does. That's how the standard library gives `Vec<T>` its `Clone` (only when `T: Clone`) and `Option<T>` its `PartialEq`.

Because the rule is "whenever `T` is `Display`", it applies to its own output. `Case<Exhibit>` is `Display`, so `Case<Case<Exhibit>>` is too, and the tests print a room of cases with no extra code. As with generic functions, the compiler makes a separate copy of each method for each `T` it's used with (*monomorphisation*), so the copy of `labels` for `Case<Coin>` goes straight to `Coin`'s `fmt`, with nothing to look up at run time.

`T: ToString`, as the first help suggested, would have compiled for `labels`, because every `Display` type is `ToString`. But the `Display` impl needs `T: Display` anyway, and one bound that says what you mean reads better than two that happen to line up.

Putting the bound on the struct, `pub struct Case<T: fmt::Display>`, or on the first block can be made to compile too, but then a case can't hold anything that doesn't print, and the `PackingCrate` test stops compiling.

<!-- stage: stretch1 -->
`trait Label: fmt::Display` says "to be `Label`, a type must also be `Display`".

```rust
pub trait Label: fmt::Display {
    fn label(&self) -> String {
        self.to_string().to_uppercase()
    }
}

impl fmt::Display for Specimen {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}, found at {}", self.name, self.place)
    }
}

impl Label for Exhibit {}
impl Label for Specimen {}
impl<T: Label> Label for Case<T> {}
```

A supertrait is a requirement, not inheritance. `Label` doesn't take over `Display`'s `fmt`: each type still writes its own `impl Display`, separately, and an `impl Label` block can't contain `fmt`. What the supertrait gives is knowledge. Anywhere a type is known to be `Label` (inside the trait, where it's `Self`, or behind a `T: Label` bound) the compiler knows it's `Display` too, so `to_string()` and `{item}` work. The tests' `shown<T: Label>` relies on that, and so does `impl<T: Label> Label for Case<T>`: being `Label` needs `Case<T>: Display`, which needs `T: Display`, which `T: Label` now guarantees.

The cost is on the other side. Every type that implements `Label` has to bring a `Display` impl, which is the E0277 "required by a bound in `Label`" that `Specimen` hit. That's the point: a label printer that can't print a type's text shouldn't accept it.

The two routes the compiler's help offered don't do this. `trait Label: ToString` gives `to_string` but not `{}` formatting, and `Case`'s `Display` impl needs real `Display`, so the `Case` impl fails. `where Self: fmt::Display` on `label` alone compiles, but it's a condition on one method: a `T: Label` bound would no longer tell the compiler `T` is `Display`, and `Label` could be implemented by types whose `label` can't be called at all.

`Self` in a trait is the implementing type, which is unknown while the trait is being compiled. A default method can only use what the trait, its supertraits and its other methods promise, which is why Hire shop's `quote` could call `daily_rate` but not touch any fields.

<!-- stage: stretch2 -->
The orphan rule exists for *coherence*: in a whole program, built from all its crates, there must be at most one impl of a given trait for a given type, so that `{}` on a value always means one thing.

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Gallery(pub Vec<Exhibit>);

impl fmt::Display for Gallery {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let exhibits = &self.0;
        // the rest unchanged
    }
}

impl Label for String {}
```

If any crate could implement any trait for any type, two crates could both write `impl Display for Vec<u8>`, each fine alone, and a program using both would have two. Worse, the standard library could never add an impl, say a `Display` for `Vec<T>`, without breaking someone. So only a crate that owns the trait or the type may write the impl. That crate is the only one that can see every impl that might overlap with it, so the compiler can check for clashes there.

The precise rule, from the Rust Reference: for `impl<P..> Trait<T1..> for T0`, either the trait is local, or at least one of `T0`, `T1`, ... is a local type, and no bare type parameter like `P` comes before the first local one. A local type is one defined in this crate; `Vec<Exhibit>` isn't, because the outer type is `Vec`. The trait's type arguments count, which is why Paint mixer's `impl From<Rgb> for u32` was allowed: neither `From` nor `u32` is yours, but `Rgb` is. The "uncovered type parameters" in the note are that last condition; this impl had none.

A newtype is the usual way round. `Gallery` is local, so `Display for Gallery` is allowed, and it adds no data and no work at run time. The price is the `.0`. A type alias doesn't help, because the rule looks at the type, not its name.

`impl Label for String` is the other allowed shape: your trait, anyone's type. The standard library has never heard of `Label`, so the only crate that can write `Label for String` is yours.

<!-- stage: stretch3 -->
The tests' `Fossil` is the reason for a blanket impl: no impl that names a type can cover a type the library has never seen.

```rust
// stretch3.rs: Notice keeps its Display, and loses its impl Label.
impl<T: fmt::Display> Label for T {}

// stretch1.rs keeps the trait, and Specimen with its Display impl. It loses
// impl Label for Exhibit, impl Label for Specimen and impl<T: Label> Label for Case<T>.

// stretch2.rs keeps Gallery and loses impl Label for String.
```

It's the core's `impl<T: fmt::Display> fmt::Display for Case<T>` with the bare `T` after `for`: one impl for every type that meets the bound. `to_string` works on every `Display` type because of std's `impl<T: fmt::Display + ?Sized> ToString for T` (`?Sized` lets `T` be `str` too). Because `Label` is your trait, the orphan rule allows it; `impl<T: Label> fmt::Display for T` would be the other way round, and is refused with E0210, a foreign trait for a bare type parameter.

The conflicts are overlap. Coherence means one impl per trait per type, and `Exhibit` matched both `impl Label for Exhibit` and the blanket impl, because `Exhibit` is `Display`. The compiler doesn't compare bodies. Each pair has one impl that can go: the hand-written one, since the blanket impl gives the same default `label`, and only the blanket impl reaches `Fossil`. `Case<_>` shows overlap is checked between generic impls too: any `Case<T>` whose `T` is `Label` is also `Display`, so both covered it.

`Notice` is where it costs something. Its own `label` was more specific than the blanket impl, and some languages, and nightly Rust behind an unstable feature called specialisation, would let the more specific impl win. Stable Rust doesn't, so the override had to go, and with the supertrait every label is now the display text in capitals.

If a custom label matters more than reach, there are two real alternatives. Keep a hand-written `impl Label` for each type and no blanket impl, at the price of no labels for types you can't name. Or bound the blanket impl on a marker trait, an empty trait such as `trait PlainLabel {}`, so it's `impl<T: fmt::Display + PlainLabel> Label for T {}`: types opt in with `impl PlainLabel for Coin {}`, and `Notice`, which doesn't, can keep its own `impl Label`. The compiler accepts that because `PlainLabel` is local, so it can see that `Notice` never implements it.
