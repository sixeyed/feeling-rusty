A railway station's left luggage office runs on a small library. It was written for suitcases: a `Locker` held one `Suitcase`, and that was that. Now the office takes prams, bikes and parcels too, so someone started turning `Locker` into a `Locker<T>` that can hold one item of any type. They stopped halfway, and nothing compiles. Your job is to finish it. The method bodies are right; it's the types around them that need fixing. The compiler errors are the exercise, so read each one to the end before you change anything.

<!-- stage: core -->
A *type parameter* is a placeholder for a type that the code using it gets to choose. `pub struct Locker<T>` says "a locker of something, and inside this definition the something is called `T`". `Locker<Suitcase>` and `Locker<String>` are then two different types made from the one definition, and the compiler checks each of them as if you had written it out by hand.

A type parameter only exists where it is declared. The struct declares it with `struct Locker<T>`. An `impl` block has to declare it again, as `impl<T> Locker<T>`: the first `<T>` introduces the name, the second uses it. A free function declares its own, after its name: `fn first_free<T>(...)`.

Fix `src/lib.rs` so it has exactly these items. Keep the type parameter: the compiler will offer to remove it, and that would undo the whole idea.

```rust
pub struct Locker<T>            // fields: number: u32, contents: Option<T>

impl<T> Locker<T> {
    pub fn new(number: u32) -> Locker<T>
    pub fn number(&self) -> u32
    pub fn is_empty(&self) -> bool
    pub fn store(&mut self, item: T) -> Result<(), T>
    pub fn peek(&self) -> Option<&T>
    pub fn collect(&mut self) -> Option<T>
}

pub fn first_free<T>(lockers: &[Locker<T>]) -> Option<u32>
```

The first build reports three kinds of error:

- **E0425** "cannot find type `T` in this scope", four times: three inside the `impl` block and one in `first_free`. They are all about where `T` is declared.
- **E0392** "type parameter `T` is never used", on the struct. A struct that declares `<T>` has to use `T` in a field.
- **E0107** "missing generics for struct `Locker`": a plain `Locker` in a type isn't a complete type. It has to say what the locker holds.

Fix those and one more turns up: **E0308** "mismatched types", "expected type parameter `T`, found `Suitcase`", in `store`. That method still remembers the suitcase-only days.

```rust
let mut locker: Locker<Suitcase> = Locker::new(7);
locker.store(Suitcase { weight_kg: 18, owner: String::from("Asha") });   // Ok(())
locker.peek();      // Some(&Suitcase { weight_kg: 18, owner: "Asha".to_string() })

let mut prams: Locker<String> = Locker::new(8);
prams.store(String::from("pram"));    // Ok(())
prams.store(String::from("buggy"));   // Err("buggy".to_string()): it's full, so you get it back
prams.collect();                      // Some("pram".to_string()), and the locker is empty again

first_free(&row)    // the number of the first empty locker in the row, or None if all are in use
```

<!-- stage: stretch1 -->
The stock-take lives in `src/stretch1.rs`, which the compiler hasn't seen yet. Add this to `lib.rs`:

```rust
pub mod stretch1;
```

The crate stops compiling again, core tests included, until the new module is fixed. It has three functions, and when you're done they must have these signatures:

```rust
pub fn find<T: PartialEq>(lockers: &[Locker<T>], wanted: &T) -> Option<u32>
pub fn largest<T: PartialOrd>(lockers: &[Locker<T>]) -> Option<&T>
pub fn stock_take<T: Clone>(lockers: &[Locker<T>]) -> Vec<T>
```

In the file they are declared with a bare `<T>`. Inside a generic function the compiler knows nothing about `T` except what the signature promises, and a bare `T` could be any type at all, including one that can't be compared or copied. So the body may only do what every type can do. `T: PartialEq` is a *bound*: it limits `T` to types that can be compared with `==`, and in return the body may use `==` on them. The names are the ones you've been deriving. A derive gives your type an ability; a bound asks for it.

You'll meet these errors first:

- **E0369** "binary operation `==` cannot be applied to type `&T`", in `find`.
- **E0369** "binary operation `>` cannot be applied to type `&T`", in `largest`.
- **E0308** "mismatched types", "expected type parameter `T`, found `&T`", in `stock_take`, with the note "`T` does not implement `Clone`, so `&T` was cloned instead". A reference can always be copied, so when `T` itself can't be cloned, `item.clone()` copies the reference and you get another `&T` instead of a `T`.

Each one has a help line that suggests a bound, written out in full as `std::cmp::PartialEq`. The short name is fine: `PartialEq`, `PartialOrd` and `Clone` are always in scope.

Once the library compiles there is one more error, in `tests/stretch1.rs` this time: **E0277** "can't compare `Suitcase` with `Suitcase`", at the call to `largest`. A bound is a promise the caller has to keep, and `Suitcase` doesn't yet derive `PartialOrd`. Fix that in `lib.rs`; don't take the bound off. A derived ordering compares fields in the order they are declared, and `Suitcase` declares `weight_kg` first, so the largest suitcase is the heaviest one.

```rust
// lockers 1 to 4: Asha's 18 kg case, nothing, Ben's 23 kg case, Chidi's 9 kg case
find(&row, &bens_case)   // Some(3)
largest(&row)            // Some(&bens_case): empty lockers are skipped, and a tie goes to the first
stock_take(&row)         // copies of all three cases, in locker order; the lockers keep theirs
```

<!-- stage: stretch2 -->
Add the next module to `lib.rs`:

```rust
pub mod stretch2;
```

`src/stretch2.rs` is the counter: a member of staff takes an item and gives the customer a ticket. A `Ticket<K, V>` has two type parameters, `K` for the code the customer keeps and `V` for the item the office keeps. They are independent, so a ticket can be a `Ticket<u32, Suitcase>` or a `Ticket<String, String>`. When you're done the module has these items:

```rust
pub struct Ticket<K, V>   // private fields: code: K, item: V. Derives Debug and PartialEq.

impl<K, V> Ticket<K, V> {
    pub fn new(code: K, item: V) -> Ticket<K, V>
    pub fn code(&self) -> &K
    pub fn item(&self) -> &V
    pub fn into_parts(self) -> (K, V)
    pub fn relabel<C>(self, code: C) -> Ticket<C, V>
}

pub fn claim<K: PartialEq, V>(tickets: &mut Vec<Ticket<K, V>>, code: &K) -> Option<V>
```

`relabel` declares a type parameter of its own, `C`, after the method's name. The caller picks `C` each time they call it, separately from the `K` the ticket started with, so the office can swap old numbered tickets for text codes.

The errors this time:

- **E0107** "struct takes 2 generic arguments but 1 generic argument was supplied", in `claim`.
- **E0308** "mismatched types", three times: "expected type parameter `K`, found type parameter `V`" and the reverse in `into_parts`, and "expected type parameter `K`, found type parameter `C`" in `relabel`.

The E0308s carry a note: "you might be missing a type parameter or trait bound". Nothing is missing here; types are in the wrong places. For one function the fix belongs in the body and for the other in the signature, and the doc comments say what each should do.

```rust
let ticket = Ticket::new(101, asha_case);   // a Ticket<u32, Suitcase>
ticket.code()                               // &101
ticket.into_parts()                         // (101, asha_case)

Ticket::new(101, asha_case).relabel(String::from("LL-0101"))   // a Ticket<String, Suitcase>

// tickets: 101 for Asha's case, 102 for Ben's, 103 for Chidi's
claim(&mut tickets, &102)   // Some(bens_case), and ticket 102 is gone
claim(&mut tickets, &999)   // None, and nothing changes
```

<!-- stage: stretch3 -->
Add the last module to `lib.rs`:

```rust
pub mod stretch3;
```

`src/stretch3.rs` is the enquiries desk, and it compiles. Every answer is worked out with a `match` on an `Option` or a `Result`, often one `match` inside another. Rewrite each function without `match`, using these methods:

- `map` turns `Some(x)` into `Some` of something worked out from `x`, and leaves `None` alone.
- `and_then` is like `map` for a step that itself returns an `Option`, so you don't end up with an `Option` inside an `Option`.
- `ok_or(error)` turns `Some(x)` into `Ok(x)` and `None` into `Err(error)`.
- `unwrap_or(fallback)` gives the value inside a `Some`, or `fallback` for `None`.
- `ok()` goes the other way from `ok_or`: it turns a `Result` into an `Option`, dropping the error.

Each method returns a new `Option` or `Result`, so you can call the next method straight on it: `a.map(...).unwrap_or(...)`. That's *method chaining*.

`map` and `and_then` take a *closure*, a small function written in place. `|n| n + 1` is a function that takes one argument, called `n`, and returns one more than it. The body can be any expression: `|name| name.len()` calls a method, and `|n| if n > 100 { 0 } else { n }` makes a choice. Closures get a full treatment at level 4; here they are one-liners.

Keep every signature the same:

```rust
pub enum DeskError { BadCode(String), NoSuchTicket(u32) }

pub fn weight_in(locker: &Locker<Suitcase>) -> Option<u32>
pub fn day_rate(locker: &Locker<Suitcase>) -> u32
pub fn ticket_number(code: &str) -> Option<u32>
pub fn claim_by_code(tickets: &mut Vec<Ticket<u32, Suitcase>>, code: &str) -> Result<Suitcase, DeskError>
```

This stage is also checked with clippy, across the whole crate: `cargo clippy --all-targets -- -D warnings` must be clean. At the start it reports "manual implementation of `Option::map`" in `weight_in` and "manual implementation of `ok`" in `ticket_number`. Clippy doesn't recognise every `match` that could be a method, so one of this stage's tests reads `src/stretch3.rs` and fails while any line that isn't a comment still contains `match ` (a line starting with `//` is a comment). `?` is still allowed.

```rust
weight_in(&locker)             // Some(18) for Asha's case; None for an empty locker
day_rate(&locker)              // 5 up to 20 kg, 8 over 20 kg, 2 for an empty locker
ticket_number("LL-42")         // Some(42); None for "42", "LL-" or "LL-forty"
claim_by_code(&mut tickets, "LL-42")   // Ok(the case on ticket 42)
claim_by_code(&mut tickets, "42")      // Err(DeskError::BadCode("42".to_string()))
claim_by_code(&mut tickets, "LL-43")   // Err(DeskError::NoSuchTicket(43)) if there's no ticket 43
```
