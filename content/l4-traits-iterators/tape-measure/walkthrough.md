<!-- stage: core -->
Each of the starter's operators worked column by column, feet with feet and inches with inches, and never carried. 1 ft 8 in plus 6 in came out as 1 ft 14 in, and 5 ft 2 in minus 1 ft 6 in tried to work out `2 - 6` in a `u32` and panicked.

Carrying in two columns is fiddly. Working in one column isn't: turn both sides into whole inches, do the sum, and let `from_inches` split the answer back into feet and fewer than 12 inches.

```rust
impl Add for Length {
    type Output = Length;

    fn add(self, rhs: Length) -> Length {
        Length::from_inches(self.total_inches() + rhs.total_inches())
    }
}

impl Sub for Length {
    type Output = Length;

    fn sub(self, rhs: Length) -> Length {
        Length::from_inches(self.total_inches() - rhs.total_inches())
    }
}

impl Mul<u32> for Length {
    type Output = Length;

    fn mul(self, rhs: u32) -> Length {
        Length::from_inches(self.total_inches() * rhs)
    }
}

impl AddAssign for Length {
    fn add_assign(&mut self, rhs: Length) {
        *self = *self + rhs;
    }
}
```

There's nothing special about operators. `a + b` is a call to `Add::add(a, b)`, and `type Output` names what it returns, which needn't be the type you started with: subtracting one `std::time::Instant` from another gives a `Duration`. `Add` on its own means `Add<Length>`, because the trait's type parameter defaults to `Self`; `Mul<u32>` picks a different right-hand side. That's one direction only: `3 * length` would need `impl Mul<Length> for u32` as well.

`add` takes `self` by value, so `a + b` moves both operands into the call unless the type is `Copy`. `Length` is `Copy`, so the tests can keep using a length after adding it. With `String`, `a + &b` moves `a`, and `a` is gone afterwards.

`add_assign` reuses `+` instead of repeating the arithmetic, so the two can't drift apart. Subtracting a longer length still overflows, as the doc comment warns: a `u32` that would go below zero panics in a debug build and wraps around in a release build. `u32::checked_sub`, which returns `None` instead of overflowing, would let `sub` choose what happens.

Every result here has fewer than 12 inches, but a `Length` can still be written as 1 ft 12 in, because the fields are public. That decides the next three stages.

<!-- stage: stretch1 -->
The starter's `eq` compared the fields, which is exactly what `#[derive(PartialEq)]` writes. A derive is right when the fields *are* the value: two values with the same fields are equal, and two with different fields are different. A `Length` breaks the second half, because 1 ft 12 in and 2 ft 0 in have different fields and are the same length.

There are two ways to make field comparison and real equality line up.

- Give each value one way to be written. Make the fields private, normalise in every constructor and every operator, and then 1 ft 12 in can never exist. Derived `PartialEq`, `Hash` and `Ord` are then correct, and that's the better design when you can have it.
- Compare what the value means. Here the fields are public, because lengths come off the cut list as written, so un-normalised lengths will exist, and equality has to go by the length itself.

This challenge takes the second, so `eq` compares whole inches:

```rust
impl PartialEq for Length {
    fn eq(&self, other: &Length) -> bool {
        self.total_inches() == other.total_inches()
    }
}

impl Eq for Length {}
```

`eq` takes `&self` and `&Length`: comparing never needs to own anything, so `==` borrows both sides.

`Eq` has no methods. `PartialEq` already promises that equality is symmetric and transitive; `Eq` adds that every value equals itself, which is the promise `f64` can't make. Writing `impl Eq for Length {}` is you making that promise, and nothing checks it. Whole inches are `u32`s, so it holds.

Choosing this kind of equality is a decision for all three traits at once. `Hash` and `Ord` each have a rule tying them to `==`, and both of the starter's impls still go by the raw fields. The tests for this stage pass, but the type is now inconsistent, and the next stage shows what that costs.

<!-- stage: stretch2 -->
The documentation for `Hash` states the rule: when a type implements both `Hash` and `Eq`, `k1 == k2` must imply `hash(k1) == hash(k2)`. A `HashSet` depends on it. It uses a value's hash to choose where to look, and only compares with `==` the values it finds there. The starter hashed 2 ft 0 in as the numbers 2 and 0, and 1 ft 12 in as 1 and 12, so the set looked for the second one in a different place, never compared it with the first, and stored both.

Not every time, though. The set only uses part of each hash, so now and then two different hashes still lead it to compare the two lengths with `==`, and the duplicate is caught by luck. It's rare, but it happens. That's why the tests don't rely on one pair in a set. `hash_of` uses a hasher that starts the same way on every run, so its test fails every time the rule is broken, and the set tests use enough lengths that luck practically never passes them.

The fix is to hash exactly what `eq` compares:

```rust
impl Hash for Length {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.total_inches().hash(state);
    }
}
```

`hash` is generic over `H`, so this one impl works with a `HashSet`'s randomly seeded hasher and with the test's `DefaultHasher`.

The rule only runs one way. Unequal values may share a hash, so hashing a constant is legal, but then every value lands in the same place and every lookup compares against everything. Hashing a part of what `eq` compares is also legal; hashing anything `eq` ignores, like the raw fields here, is not.

The documentation calls breaking the rule a *logic error*. What happens isn't specified, and can be duplicates, lookups that miss, wrong counts or even panics, but it is never undefined behaviour: safe code stays memory-safe.

The derive is right when `PartialEq` is derived too, since both then use the fields. Clippy's `derived_hash_with_manual_eq` lint, an error by default, stops you deriving `Hash` next to a hand-written `PartialEq`. Here that derive would have hashed the fields, which is where this stage started.

<!-- stage: stretch3 -->
Associated constants first:

```rust
impl Length {
    pub const INCHES_PER_FOOT: u32 = 12;
    pub const ZERO: Length = Length { feet: 0, inches: 0 };

    pub fn from_inches(inches: u32) -> Length {
        Length {
            feet: inches / Self::INCHES_PER_FOOT,
            inches: inches % Self::INCHES_PER_FOOT,
        }
    }
}
```

A field is stored in every `Length`. An associated constant belongs to the type: there's one, and no `Length` gets any bigger. A `const` at the top of the module would work too, but its name would float free of the type it describes. `Length::ZERO` reads like `u32::MAX`, which is an associated constant of `u32`, and traits can require them as well. A constant is worked out at compile time, which is why `ZERO` can't call `from_inches`. A `const fn` is a function the compiler is allowed to run at compile time, so declaring `from_inches` as `pub const fn` would let `ZERO` call it.

Now the order. The rules in the documentation: `partial_cmp(a, b)` must be `Some(Equal)` exactly when `a == b`, and an `Ord` type's `partial_cmp` must agree with its `cmp`. The starter broke both, with two separate field-by-field comparisons. A `BTreeMap` decides whether a key is already there by asking `cmp` for `Equal`, so it kept 1 ft 12 in and 2 ft 0 in as two keys. Fixing only `cmp` isn't enough either: `<` comes from `PartialOrd`, and code written against `Ord`, `sort` included, may use either.

```rust
impl Ord for Length {
    fn cmp(&self, other: &Length) -> Ordering {
        self.total_inches().cmp(&other.total_inches())
    }
}

impl PartialOrd for Length {
    fn partial_cmp(&self, other: &Length) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
```

`Some(self.cmp(other))` is the standard shape for any type that is `Ord`, and Clippy warns about the starter's version with `non_canonical_partial_ord_impl`. As with `Hash`, breaking the rules is a logic error: sorted output in the wrong order and maps with duplicate keys, but never undefined behaviour.

So, when to derive? When equality means "same fields", derive `PartialEq`, `Eq`, `Hash`, `PartialOrd` and `Ord` together; they agree with each other by construction, and the derived order compares fields in the order they're declared. When it doesn't, write all of them by hand from one source, as these all use `total_inches`. Leaving some on the fields while others go by meaning is exactly the state each stage of this challenge started from.
