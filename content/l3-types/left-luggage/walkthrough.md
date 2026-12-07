<!-- stage: core -->
Every error in the first build is about one question: where does `T` come from?

`impl Locker<T>` gets E0425 because, without `impl<T>`, `T` is read as the name of an ordinary type, like `Suitcase`, and there is no type called `T`. The help line shows the fix: `impl<T>` declares the parameter for the whole block, and `Locker<T>` after it uses it. `first_free` is the same mistake on a function, and a function declares its parameter after its name.

E0392 is the struct saying `<T>` and then never using it: the field still holds `Option<Suitcase>`. Rust insists that every type parameter of a struct appears in its fields. The help offers to remove `T`, or mentions `PhantomData`, which is for the rare case where a parameter really has no field. Neither applies; the field is what's out of date.

E0107 is `-> Locker` in `new`. Inside the block there is no such type as a bare `Locker`, only `Locker<T>`. (`Self` would also do: in an `impl` block it means the type being implemented, here `Locker<T>`.)

```rust
#[derive(Debug)]
pub struct Locker<T> {
    number: u32,
    contents: Option<T>,
}

impl<T> Locker<T> {
    pub fn new(number: u32) -> Locker<T> {
        Locker {
            number,
            contents: None,
        }
    }

    pub fn store(&mut self, item: T) -> Result<(), T> {
        if self.contents.is_some() {
            return Err(item);
        }
        self.contents = Some(item);
        Ok(())
    }

    // number, is_empty, peek and collect are unchanged.
}

pub fn first_free<T>(lockers: &[Locker<T>]) -> Option<u32> {
    for locker in lockers {
        if locker.is_empty() {
            return Some(locker.number());
        }
    }
    None
}
```

Once the declarations are right, the E0308 in `store` appears: the field holds a `T` and the parameter is still a `Suitcase`. Notice why `store` returns `Result<(), T>` rather than `bool`. The item was moved in, so if the locker is full, handing it back in the `Err` is the only way the caller gets it again.

The tempting wrong turn is `impl Locker<Suitcase>`, with `Suitcase` written wherever the methods say `T`. That gives the methods to suitcase lockers only, so `first_free`, which takes lockers holding any `T`, fails with E0599, "no method named `is_empty` found for reference `&Locker<T>`". A `Locker<String>` would have no methods at all. Generic code costs nothing at run time: the compiler makes a separate copy of `Locker`'s methods for each type you use it with, as if you had written them by hand.

<!-- stage: stretch1 -->
Rust checks a generic function's body once, for every possible `T`, before it knows what types will be passed in. So the body can only use abilities that the signature promises `T` has, and with a bare `<T>` it promises nothing. A bound makes the promise. `PartialEq`, `PartialOrd` and `Clone` are *traits*: named sets of abilities, the same names you put in a derive line. Level 4 is about writing traits of your own; here you only ask for the standard ones.

```rust
pub fn find<T: PartialEq>(lockers: &[Locker<T>], wanted: &T) -> Option<u32> {
    // body unchanged: `item == wanted` is now allowed
}

pub fn largest<T: PartialOrd>(lockers: &[Locker<T>]) -> Option<&T> {
    // body unchanged: `item > best` is now allowed
}

pub fn stock_take<T: Clone>(lockers: &[Locker<T>]) -> Vec<T> {
    let mut list = Vec::new();
    for locker in lockers {
        let item = match locker.peek() {
            Some(item) => item,
            None => continue,
        };
        let copy: T = item.clone();
        list.push(copy);
    }
    list
}
```

The `stock_take` error is the strange one. A shared reference can always be copied, so `&T` has a `clone` method of its own whatever `T` is. Without the bound, `item.clone()` finds that one and gives you a second `&T`. The type annotation on `copy` makes the error appear on that line, instead of later where `list` is returned; the note under it explains what happened.

A bound works in two directions. Inside the function it allows `==`, `>` or `.clone()`; at every call it is a requirement. That's why the last error, E0277, is reported in the test file: `largest(&row)` with a row of suitcases asks for a `Suitcase` that can be ordered. The fix is `PartialOrd` on `Suitcase`'s derive line. A derived ordering compares the first field, and only looks at the next one on a tie, so the field order in the struct decides that the largest suitcase is the heaviest.

Don't put the bound on the struct, as `struct Locker<T: Clone>`. Then nothing could go in a locker unless it could be copied, just because one function copies. Put each bound on the function that needs it.

As an aside, `let Some(item) = locker.peek() else { continue };` says the same as the `match` above in one line.

<!-- stage: stretch2 -->
A struct with two type parameters has to be given both, every time, in the order it declares them. `Vec<Ticket<K>>` in `claim` is E0107: "struct takes 2 generic arguments but 1 generic argument was supplied". The function already declares `V` and returns `Option<V>`, so the only thing missing is saying that the tickets hold `V`s.

`into_parts` is the interesting one. Inside `impl<K, V>`, `K` and `V` are two different types, even though a caller may later choose the same type for both. That is why the compiler catches `(self.item, self.code)`. A version written only for `Ticket<String, String>` would have compiled with the swap, and the mistake would have waited for a test, or a customer, to find it.

`relabel` declares its own parameter, `C`. The error points at `code` in the body, but the body is right: it builds a new ticket with the new code and the old item. The signature is wrong, because it says the result is a `Ticket<K, V>`. It is a `Ticket<C, V>`. It can't be `Self`, because `Self` is the ticket type you started with.

```rust
impl<K, V> Ticket<K, V> {
    pub fn into_parts(self) -> (K, V) {
        (self.code, self.item)
    }

    pub fn relabel<C>(self, code: C) -> Ticket<C, V> {
        Ticket {
            code,
            item: self.item,
        }
    }
}

pub fn claim<K: PartialEq, V>(tickets: &mut Vec<Ticket<K, V>>, code: &K) -> Option<V> {
    let mut i = 0;
    while i < tickets.len() {
        if tickets[i].code == *code {
            let ticket = tickets.remove(i);
            return Some(ticket.item);
        }
        i += 1;
    }
    None
}
```

The note under each E0308, "you might be missing a type parameter or trait bound", is a guess that fits other situations. Here a bound couldn't help: no trait turns a `V` into a `K`.

Look at the bounds on `claim`: `K: PartialEq` because it compares codes, and nothing on `V`, because the items are only moved, never looked at. Each parameter gets exactly the bounds its own uses need. You've already used a type built this way: `HashMap<K, V>` is generic over a key type and a value type, and its lookup methods ask things of `K` (it must be hashable and comparable) and nothing of `V`.

<!-- stage: stretch3 -->
Each `match` here has one of a few shapes, and each shape has a method on `Option` or `Result` that says it in one word.

```rust
pub fn weight_in(locker: &Locker<Suitcase>) -> Option<u32> {
    locker.peek().map(|case| case.weight_kg)
}

pub fn day_rate(locker: &Locker<Suitcase>) -> u32 {
    weight_in(locker)
        .map(|kg| if kg > 20 { 8 } else { 5 })
        .unwrap_or(2)
}

pub fn ticket_number(code: &str) -> Option<u32> {
    code.strip_prefix("LL-")
        .and_then(|digits| digits.parse().ok())
}

pub fn claim_by_code(
    tickets: &mut Vec<Ticket<u32, Suitcase>>,
    code: &str,
) -> Result<Suitcase, DeskError> {
    let number = ticket_number(code).ok_or(DeskError::BadCode(code.to_string()))?;
    claim(tickets, &number).ok_or(DeskError::NoSuchTicket(number))
}
```

`weight_in` is the plain `map` shape: `Some` in, `Some` out, `None` passed along. `day_rate` adds a fallback, and the `match` on `true` and `false` becomes an `if` expression inside the closure.

`ticket_number` needs `and_then`, not `map`. The closure returns an `Option<u32>`, so `map` would wrap that in another `Some` and give an `Option<Option<u32>>`. `and_then` uses the closure's `Option` as the answer. `parse` knows to read a `u32` because the function's return type says so.

In `claim_by_code`, `ok_or` gives each failure its own error, and `?` returns the first one early, just as in the vending machine's parser.

`ok_or` builds its error value before it knows whether it will be needed, so `BadCode(code.to_string())` allocates a `String` even when the code is fine. `ok_or_else(|| DeskError::BadCode(code.to_string()))` takes a closure with no arguments instead, and only calls it on `None`. Clippy doesn't insist on it by default; for a short string at a desk, either is fine. Similarly, `map(...).unwrap_or(2)` can be written `map_or(2, ...)`.

The mistake to avoid is `unwrap()` where you meant `unwrap_or`. It compiles, and it panics on the first empty locker.
