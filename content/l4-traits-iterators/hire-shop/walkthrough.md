<!-- stage: core -->
A trait is a promise with a name. `Hire` says: anything that can be hired has a `daily_rate` method that takes `&self` and returns a `u32`. Each `impl Hire for ...` block keeps the promise for one type, in that type's own way. `Drill`'s block is the one you wrote from nothing: the `impl` line names the trait and the type, and the method inside has to match the trait's signature exactly, `&self` and `u32` included, or the compiler reports E0053, "method `daily_rate` has an incompatible type for trait".

```rust
pub trait Hire {
    fn daily_rate(&self) -> u32;
}

impl Hire for Ladder {
    fn daily_rate(&self) -> u32 {
        if self.length_m <= 3 {
            8
        } else if self.length_m <= 6 {
            12
        } else {
            18
        }
    }
}

impl Hire for Drill {
    fn daily_rate(&self) -> u32 {
        if self.hammer {
            14
        } else {
            9
        }
    }
}
```

Checking the bands from the shortest up means each `else if` only has to test the upper limit: by the time it runs, the ladder is already known to be longer than the band before.

The bodies are ordinary methods. What's new is where they live. With a plain `impl Ladder` block, `daily_rate` would be a method of ladders that happens to share a name with a method of drills, and nothing would connect them. As trait methods they are two answers to one question, and the test's `rate_of<T: Hire>` can accept either. That's the same bound you wrote in Left luggage, with the shop's trait where `PartialOrd` was: inside `rate_of` the compiler only knows that `T` implements `Hire`, so `daily_rate` is all it can call.

Calling a generic function like that costs nothing at run time. The compiler makes a separate copy of `rate_of` for each type it is called with, one for `Ladder` and, once the next stage's tests call it with a drill, one for `Drill`, and in each copy the call goes straight to that type's `daily_rate`. This is called *monomorphisation*, and the calls are *statically dispatched*: which method runs is settled when the program is compiled.

The scope rule catches people out. Trait methods only resolve where the trait is imported, which is why the tests name `Hire` in their `use` line. Inside `lib.rs` the trait is defined in the same module, so it's already in scope.

<!-- stage: stretch1 -->
A default method is written once, in the trait, and every implementing type gets it.

```rust
pub trait Hire {
    fn daily_rate(&self) -> u32;

    fn quote(&self, days: u32) -> u32 {
        let charged_days = days / 7 * 5 + days % 7;
        charged_days * self.daily_rate()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Van {
    pub seats: u32,
}

impl Hire for Van {
    fn daily_rate(&self) -> u32 {
        if self.seats <= 3 {
            45
        } else {
            60
        }
    }

    fn quote(&self, days: u32) -> u32 {
        days * self.daily_rate() + 25
    }
}
```

`days / 7` is the number of full weeks, because integer division drops the remainder, and `days % 7` is what's left. Five days for each week plus the rest is the number of days to charge.

Look at what the default body can use. It can't touch `length_m` or `hammer`: the trait doesn't know which type it's running for, so it knows nothing about fields. It can call the trait's other methods on `self`, because every implementing type is certain to have them. That's the usual pattern: a few required methods that each type must write, and default methods built on top of them.

`Van`'s `quote` replaces the default completely. There's no way to call the trait's default version from inside the override, so if a van wanted "the default plus 25" it would have to repeat the rule. Here vans have a different rule anyway, and the override still uses `self.daily_rate()`.

The mistake this stage's tests catch is writing `quote` in every `impl` block instead of once in the trait. It works for the shop's own types, but the tests' `Sander` only gives `daily_rate`, and a trait with no default makes that a compile error.

One quirk of the shop's rule: a 6-day hire costs more than a 7-day one, because six days are all charged and a week counts as five.

<!-- stage: stretch2 -->
`Display` is a trait from the standard library, with one required method, `fmt`. Implementing it is just like implementing `Hire`.

```rust
use std::fmt;

impl fmt::Display for Ladder {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} m ladder", self.length_m)
    }
}

impl fmt::Display for Drill {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.hammer {
            write!(f, "hammer drill")
        } else {
            write!(f, "drill")
        }
    }
}

impl fmt::Display for Van {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}-seat van", self.seats)
    }
}

pub fn invoice<T: Hire + fmt::Display>(item: &T, days: u32) -> String {
    let unit = if days == 1 { "day" } else { "days" };
    format!("{item} for {days} {unit}: £{}", item.quote(days))
}
```

`{}` in any format string calls the value's `fmt`, and `write!` sends the text to the `Formatter`, which might be building a `String` or writing to the terminal. Writing straight into it, rather than building a `String` with `format!` and writing that, saves an allocation.

`to_string` came free because the standard library implements its `ToString` trait for every type that implements `Display`. You write `fmt`, and `to_string`, `format!` and `println!` all work.

`invoice` asks for two traits with `+`. `Hire` lets it call `quote`, and `Display` lets it put `item` in a format string. Leave either one out and the body stops compiling, because inside the function `T` can do only what the bound says. The same one function then works for ladders, vans and a `Sander` defined in the test file, which `lib.rs` has never seen. The van's invoice uses the van's own `quote`, because the call goes to whichever `quote` the type has, default or override.

The non-generic alternative, an `invoice_ladder`, an `invoice_drill` and so on, would need a new function every time the shop stocks something new.

<!-- stage: stretch3 -->
A `where` clause is another place to write bounds. `fn f<T: Hire>(...)` and `fn f<T>(...) where T: Hire` mean exactly the same thing to the compiler; `where` keeps the parameter list short when the bounds are long, and lists one parameter per line.

```rust
pub fn dearer<A, B>(a: &A, b: &B, days: u32) -> String
where
    A: Hire + fmt::Display,
    B: Hire + fmt::Display,
{
    if b.quote(days) > a.quote(days) {
        b.to_string()
    } else {
        a.to_string()
    }
}

pub struct Fleet<T> {
    items: Vec<T>,
}

impl<T> Fleet<T> {
    pub fn new() -> Self {
        Fleet { items: Vec::new() }
    }

    pub fn add(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn count(&self) -> usize {
        self.items.len()
    }
}

impl<T> Fleet<T>
where
    T: Hire,
{
    pub fn total_quote(&self, days: u32) -> u32 {
        let mut total = 0;
        for item in &self.items {
            total += item.quote(days);
        }
        total
    }

    pub fn cheapest(&self) -> Option<&T> {
        let mut best = self.items.first()?;
        for item in &self.items {
            if item.daily_rate() < best.daily_rate() {
                best = item;
            }
        }
        Some(best)
    }
}
```

Each call to a generic function fixes its type parameters. With one `T`, `dearer(&sander, &van, 7)` asks for `T` to be both `Sander` and `Van`, which is the E0308. `A` and `B` are fixed separately, and a caller can still choose the same type for both.

`Fleet` puts each bound where it's needed, as `Locker` did in Left luggage. Storing and counting items asks nothing of them, so that block has no bound and a `Fleet<String>` works. Only quoting needs `Hire`, so only the second block asks for it. Calling `total_quote` on a `Fleet<String>` would be a compile error, which is right.

`cheapest` only replaces its choice on a strictly lower rate, so the first of equal items stays. The solution also has a hand-written `impl<T> Default for Fleet<T>` that calls `new`, because Clippy's `new_without_default` lint asks for one; `#[derive(Default)]` would add a `T: Default` bound you don't want.

A fleet holds one type. Ladders and vans in one collection need trait objects, which come at Level 5. As an aside, with the iterator adapters coming later in this level, `total_quote` is `self.items.iter().map(|item| item.quote(days)).sum()`, and `cheapest` is `self.items.iter().min_by_key(|item| item.daily_rate())`, which also returns the first of equal items.
