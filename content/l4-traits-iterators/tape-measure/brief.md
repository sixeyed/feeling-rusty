A joiner works from a cut list: the lengths of timber to cut for a job, in feet and inches, copied down as they were measured, so the same length can turn up as `2 ft 0 in` or as `1 ft 12 in`. The library behind the list adds lengths up wrong and counts one length written two ways as two. The functions that use `Length` are fine, and so are the tests; the trait impls on `Length` are wrong.

<!-- stage: core -->
`src/lib.rs` has the type and two helpers that already work:

```rust
#[derive(Debug, Clone, Copy)]
pub struct Length {
    pub feet: u32,
    pub inches: u32,
}

impl Length {
    pub fn from_inches(inches: u32) -> Length   // from_inches(26) is 2 ft 2 in
    pub fn total_inches(self) -> u32            // 1 ft 12 in is 24
}

pub fn total(cuts: &[Length]) -> Length         // the whole list added up, with +=
```

In Rust, `a + b` is a method call. The `+` operator is the trait `std::ops::Add`, and when the compiler sees `a + b` it calls `a.add(b)`. Any type can have `+` by implementing the trait:

```rust
use std::ops::Add;

impl Add for Length {
    type Output = Length;

    fn add(self, rhs: Length) -> Length {
        // the sum
    }
}
```

`type Output` is an associated type, like `type Error` in Paint mixer: the trait asks you to name the type that `+` gives back. `rhs` is the right-hand side. `add` takes both sides by value, and since `Length` is `Copy`, they're copied in.

The starter has four operator impls, and none of them carry:

```rust
impl Add for Length          // length + length
impl Sub for Length          // length - length; the right side is never the longer one
impl Mul<u32> for Length     // length * 3
impl AddAssign for Length    // length += length
```

`Sub` has the same shape as `Add`. In `Mul<u32>` the type in angle brackets is the right-hand side, so `length * 3` works and `length * length` doesn't; `Add` with no brackets means `Add<Length>`. `AddAssign` has no `Output`: its method is `fn add_assign(&mut self, rhs: Length)`, and it changes the left side in place.

Fix the four bodies so every result has fewer than 12 inches, carrying whole feet. The lengths that go in can have any number of inches. One test panics with "attempt to subtract with overflow": 5 ft 2 in minus 1 ft 6 in has to borrow a foot, and `2 - 6` doesn't fit in a `u32`.

The tests build lengths with a helper, `ft_in(feet, inches)`, which writes `Length { feet, inches }` exactly as given, and they check results by reading `.feet` and `.inches`. One test passes already.

```rust
ft_in(1, 8) + ft_in(0, 6)     // 2 ft 2 in
ft_in(0, 30) + ft_in(1, 20)   // 5 ft 2 in
ft_in(5, 2) - ft_in(1, 6)     // 3 ft 8 in
ft_in(2, 9) * 4               // 11 ft 0 in
```

In `add_assign`, `self` is a `&mut Length`, so `self + rhs` is **E0369** "cannot add `Length` to `&mut Length`". `*self` is the `Length` it points to.

Leave the `PartialEq`, `Eq`, `Hash`, `Ord` and `PartialOrd` impls further down alone for now. Each of the next stages is about one of them.

<!-- stage: stretch1 -->
The joiner asks how many 2 ft pieces are on the list:

```rust
pub fn how_many(cuts: &[Length], length: Length) -> usize
```

It counts with `==`, and it misses the ones written as 1 ft 12 in. `==` is a trait method too: `a == b` calls `PartialEq::eq(&a, &b)`, taking both sides by reference. The starter's impl is

```rust
impl PartialEq for Length {
    fn eq(&self, other: &Length) -> bool {
        // true if the two are the same length
    }
}
```

and its body compares the fields one by one, which is exactly what `#[derive(PartialEq)]` would write. For lengths that's wrong. Fix `eq` so two lengths are equal when they're the same length, however they were written.

```rust
ft_in(1, 12) == ft_in(2, 0)    // true
ft_in(0, 30) == ft_in(2, 6)    // true
ft_in(0, 12) == ft_in(12, 0)   // false
```

Below it is `impl Eq for Length {}`, with nothing inside. That's right as it is: `Eq` has no methods. It's a promise, on top of `PartialEq`, that every value equals itself, which `f64` can't make because `NaN != NaN`. Keep it.

Making the fields private or changing how lengths are built isn't the fix: the tests write lengths like `ft_in(1, 12)` directly, so `Length` has to cope with them.

One test passes already: different lengths were never equal. The next stage is about what this change breaks.

<!-- stage: stretch2 -->
The saw has to be set once for each different length on the list:

```rust
pub fn saw_settings(cuts: &[Length]) -> usize
```

It puts the cuts in a `HashSet` and counts what's left. With 2 ft and 1 ft 12 in on the list, it still says two settings, even though `==` now says they're the same.

A `HashSet` doesn't compare a new value with everything it holds. It *hashes* the value, turning it into a number, and uses that number to decide where to look; only the values it finds there get compared with `==`. So the standard library sets a rule for any type with both traits: if `a == b`, then `a` and `b` must hash the same. Your new `eq` broke that rule, because the starter's `Hash` still feeds the hasher the raw fields:

```rust
use std::hash::{Hash, Hasher};

impl Hash for Length {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // feed `state` whatever decides equality
    }
}
```

The method is generic: `H` is whichever hasher is doing the work, a `HashSet`'s or a test's. A `u32` is already `Hash`, so `some_number.hash(state)` feeds a number in. Fix the body so equal lengths hash the same, and different lengths, as far as possible, don't: the tests check a few of those too.

```rust
let mut lengths = HashSet::new();
lengths.insert(ft_in(2, 0));     // true
lengths.insert(ft_in(1, 12));    // false: already there
```

Some tests hash lengths directly, with this helper:

```rust
use std::hash::DefaultHasher;

fn hash_of(length: Length) -> u64 {
    let mut hasher = DefaultHasher::new();
    length.hash(&mut hasher);
    hasher.finish()
}
```

`finish` hands back the number the hasher has worked out. `DefaultHasher::new()` starts from the same state every time, so `hash_of` gives the same number for the same input on every run. A `HashSet`'s hasher is seeded with random numbers, different for every set, which is why the set tests use more than two lengths.

Deleting the impl and deriving `Hash` instead gives the starter's code back: the derive hashes the fields.

<!-- stage: stretch3 -->
Two jobs. First, the magic numbers. `12` appears in `from_inches` and `total_inches`, and `total` starts from `Length { feet: 0, inches: 0 }`. Give them names, as *associated constants* in the `impl Length` block:

```rust
impl Length {
    pub const INCHES_PER_FOOT: u32 = 12;
    pub const ZERO: Length = /* no length at all */;
}
```

Outside the block they're `Length::INCHES_PER_FOOT` and `Length::ZERO`; inside it, `Self::INCHES_PER_FOOT` works too. Use them in place of the `12`s and the zero length. Until they exist, this stage's tests stop with **E0599** "no associated function or constant named `ZERO` found for struct `Length` in the current scope", and the same for `INCHES_PER_FOOT`. Leave off `pub` and it's **E0624** "associated constant `INCHES_PER_FOOT` is private". A constant's value is worked out when the program is compiled, and `Length::from_inches(0)` would be **E0015** "cannot call non-const associated function `Length::from_inches` in constants", so write `ZERO` as a struct literal.

Second, the order. The joiner wants the list sorted and a tally, shortest first:

```rust
pub fn tally(cuts: &[Length]) -> BTreeMap<Length, u32>
```

A `BTreeMap` and `sort` need the `Ord` trait to put lengths in order, and the `<`, `>`, `<=` and `>=` operators come from `PartialOrd`. You derived both in Door list. Written by hand they look like this:

```rust
use std::cmp::Ordering;

impl Ord for Length {
    fn cmp(&self, other: &Length) -> Ordering {
        // Ordering::Less, Ordering::Equal or Ordering::Greater
    }
}

impl PartialOrd for Length {
    fn partial_cmp(&self, other: &Length) -> Option<Ordering> {
        // the same answer, in Some
    }
}
```

`cmp` says whether `self` comes before, with or after `other`, and a `u32` has a `cmp` of its own: `a.cmp(&b)`. `partial_cmp` returns an `Option` because some types have pairs that can't be put in order at all (`NaN` again). The rules: `cmp` must say `Equal` exactly when `==` says true, and `partial_cmp` must give the same answer as `cmp`, in a `Some`. The starter breaks both. Each impl has its own field-by-field comparison, so 1 ft 12 in comes before 2 ft 0 in, and 1 ft 14 in comes before 2 ft 0 in too.

Fix both so lengths are ordered by how long they are. Sorting with a helper of your own doesn't help: the tests call `sort`, `cmp` and `<` themselves.

```rust
ft_in(1, 14) > ft_in(2, 0)                     // true
ft_in(1, 12).cmp(&ft_in(2, 0))                 // Ordering::Equal
tally(&[ft_in(1, 14), ft_in(2, 0), ft_in(1, 12)])
// two keys: 2 ft 0 in with a count of 2, then 1 ft 14 in with 1
```
