A running club's 10k has a small timing library: who finished, who won, the results sheet, the bib numbers for late entries. It works, and every function in it is written with the `for` loops, `push` calls and running totals you've used since Level 1. Your job is to rewrite it with iterator methods, one file per stage, keeping what each function does exactly as it is.

The field is a `Vec<Runner>` in bib order. `Runner` and the `clock` helper in `src/lib.rs` are done; leave them as they are:

```rust
pub struct Runner {
    pub bib: u32,
    pub name: String,
    pub club: String,
    pub seconds: Option<u32>,   // None: didn't finish
}

Runner::new(101, "Ana Lima", "Riverside Harriers", Some(1865))
clock(1865)   // "31:05"
```

Every stage is checked three ways: its tests, clippy (`cargo clippy --all-targets -- -D warnings` must be clean), and a look at that stage's file, which must not contain `for`, `while` or `loop` outside comments. Write each stage's functions in the file it names, as chains, not as a loop moved somewhere else.

<!-- stage: core -->
Work in `src/lib.rs`. Every function there builds a `Vec` by looping and pushing. An iterator chain says the same thing as a pipeline: where the items come from, which to keep, what to turn each one into, and what to build at the end.

```rust
runners
    .iter()                   // each runner, as a &Runner
    .filter(|runner| ...)     // keep the ones the closure says true to
    .map(|runner| ...)        // turn each one into something else
    .collect()                // build the Vec the return type asks for
```

Each step takes a closure, as Sale day's functions did. The methods this stage needs:

- `iter()` on a slice or `Vec` gives an iterator over references to the items: `&Runner` here, `&u32` on a `&[u32]`.
- `filter` keeps the items its closure returns `true` for. The closure is given a reference to each item, so on an iterator of `&Runner` it gets a `&&Runner`. Reading a field through it, `runner.club`, works as usual.
- `map` turns each item into something else.
- `copied` turns `&u32` items into `u32`s, for types that are `Copy`; `cloned` does the same by calling `clone`, for any `Clone` type.
- `filter_map` does a `filter` and a `map` in one step, with a closure that returns an `Option`: `Some(x)` keeps `x`, `None` drops the item.
- `collect` runs the chain and builds a collection. Which collection is decided by the type it's going into, here the function's return type.

Three functions keep their signatures:

```rust
pub fn non_finishers(runners: &[Runner]) -> Vec<u32>
pub fn club_runners(runners: &[Runner], club: &str) -> Vec<Runner>
pub fn times_under(times: &[u32], limit: u32) -> Vec<u32>
```

- `non_finishers` gives the bibs of the runners with no time, in bib order.
- `club_runners` gives copies of the runners from `club`, in bib order.
- `times_under` gives the times strictly under `limit`, in the order given.

The fourth changes. `finishers` builds a `Vec` that most callers only go through once, to count it or find the first. Make it return the iterator itself, and let the caller decide what to do with it:

```rust
pub fn finishers(runners: &[Runner]) -> impl Iterator<Item = &Runner>
```

`impl Iterator<Item = &Runner>` in return position works like Sale day's `impl Fn`: some iterator type that yields `&Runner`s, without saying which. `Item` is the iterator's associated type, as `Output` was `Add`'s in Tape measure: the type of the things it yields. The `&Runner`s borrow from `runners`, and because that is the only reference passed in, the compiler works out the connection without a lifetime annotation. It yields the runners with a time, in bib order.

**The core tests don't compile until `finishers` changes**: they call iterator methods on its result, and against the old `Vec` you get E0599, "no method named `count` found for struct `Vec<&Runner>` in the current scope".

```rust
finishers(&field).count()                                     // 5
let bibs: Vec<u32> = finishers(&field).map(|r| r.bib).collect();   // [101, 103, 104, 105, 107]
non_finishers(&field)                                         // [102, 106]
club_runners(&field, "Riverside Harriers").len()              // 3
times_under(&[1865, 1702, 2210], 1800)                        // [1702]
```

Two errors are almost certain along the way. Collecting `&u32`s into a `Vec<u32>` gives E0277, "a value of type `Vec<u32>` cannot be built from an iterator over elements of type `&u32`", and the same with `Vec<Runner>` and `&Runner`: the items are references, and the `Vec` wants values. And comparing in `filter` without dereferencing gives E0308, "mismatched types", "expected `&&u32`, found `u32`", or "expected `&u32`" if the items were copied first: the closure's argument is a reference to the item.

<!-- stage: stretch1 -->
Work in `src/stretch1.rs`. These functions don't build a collection; each goes through the field to get one answer. Iterators have a method for most such answers. Each one runs the chain, and some stop as soon as they know. The ones this stage needs:

- `min_by_key(|x| ...)` and `max_by_key(|x| ...)` give the item with the smallest or largest key, as an `Option`. On a tie, `min_by_key` gives the first of the equal items and `max_by_key` the last.
- `find(|x| ...)` gives the first item the closure says `true` to, as an `Option`.
- `all(|x| ...)` says whether the closure is `true` for every item.
- `fold(start, |so_far, x| ...)` carries a value through every item, for the answers no other method gives.

The tests already pass with the starter's loops. The stage is done when `src/stretch1.rs` has no loops left.

```rust
pub fn winner(runners: &[Runner]) -> Option<&Runner>
pub fn find_runner(runners: &[Runner], bib: u32) -> Option<&Runner>
pub fn club_all_finished(runners: &[Runner], club: &str) -> bool
pub fn average_time(times: impl Iterator<Item = u32>) -> Option<u32>
```

- `winner` is the finisher with the fastest time, or `None` if nobody finished. A runner without a time never wins. In a dead heat, the runner listed first wins. You may use `finishers` from the core: `use crate::finishers;` at the top of the file.
- `find_runner` is the runner wearing `bib`, or `None`.
- `club_all_finished` is `true` when no runner from `club` is without a time.
- `average_time` is the mean of the times, rounded down, or `None` if there are none.

```rust
winner(&field).map(|r| r.bib)                       // Some(103): 103 and 105 tied, 103 is listed first
find_runner(&field, 105).map(|r| r.name.as_str())   // Some("Eve Marsh")
club_all_finished(&field, "Hill Striders")          // false: 102 didn't finish
average_time([1500, 1501].iter().copied())          // Some(1500)
average_time(finishers(&field).filter_map(|r| r.seconds))   // Some(1992)
```

`average_time` takes any iterator of `u32`s, as an `impl Iterator` parameter. `sum()` adds up an iterator's items and `count()` counts them, but an iterator can only be gone through once: `sum` uses it up, so `times.sum()` followed by `times.count()` gives E0382, "use of moved value: `times`". Get both numbers in one pass. If you try `sum` anyway, it also needs to know what type it adds up into: when nothing else pins that down, as in `let total = times.sum();` followed by arithmetic, you get "type annotations needed" (E0282 when the next line calls a method on `total`, as `checked_div` does; E0283 when it's arithmetic), and `let total: u32` fixes it. The starter's last line, `total.checked_div(count)`, does the division and gives `None` for a count of zero; keep it.

<!-- stage: stretch2 -->
Work in `src/stretch2.rs`. `collect` can build far more than a `Vec`. It builds any type that implements the `FromIterator` trait, and the standard collections all do:

- a `HashMap<K, V>` from an iterator of `(K, V)` pairs
- a `HashSet<T>` from `T`s, keeping each value once
- a `String` from `String`s, `&str`s or `char`s, joined end to end
- a `Result<Vec<T>, E>` from `Result<T, E>`s: `Ok` with every value, or the first `Err`, and it stops there

`collect` needs to be told which. The return type tells it when the chain is the function's last expression. Otherwise, annotate the variable, `let names: HashMap<u32, &str> = ...collect();`, or name the type on the call with the turbofish, `collect::<HashSet<_>>()`, where `_` lets the compiler fill in the item type. With neither, you get E0282, "type annotations needed", "cannot infer type of the type parameter `B` declared on the method `collect`".

```rust
pub fn names_by_bib(runners: &[Runner]) -> HashMap<u32, &str>
pub fn club_count(runners: &[Runner]) -> usize
pub fn results_sheet(runners: &[Runner]) -> String
pub fn parse_times(entries: &[&str]) -> Result<Vec<u32>, BadTime>
```

- `names_by_bib` maps each bib to that runner's name.
- `club_count` is how many different clubs are in the field. The collection is only a step on the way to the count, so the return type can't name it for you.
- `results_sheet` has a line for each finisher in bib order, as the bib, the name and the `clock` time, separated by spaces and ending in a newline. Runners with no time are left out.
- `parse_times` reads the timing mat's entries as seconds. The first entry that isn't a number stops it, and the error holds that entry. `BadTime` is defined at the top of the file; leave it there.

```rust
names_by_bib(&field)[&103]                     // "Cara Doyle"
club_count(&field)                             // 3
results_sheet(&field[..3])                     // "101 Ana Lima 31:05\n103 Cara Doyle 28:22\n"
parse_times(&["1865", "1702"])                 // Ok(vec![1865, 1702])
parse_times(&["1865", "19o4", "-5"])           // Err(BadTime("19o4".to_string()))
```

The tests already pass with the starter's loops. The stage is done when `src/stretch2.rs` has no loops left.

The starter's `parse_times` is the Level 3 pattern: a loop with `?` on each entry. Keep the `map_err` that turns a parse error into a `BadTime`; it's the loop around it that goes.

<!-- stage: stretch3 -->
Work in `src/stretch3.rs`. Two ideas this time.

**Iterators are lazy.** `filter`, `map` and the other adapters don't do anything when you call them: they wrap the iterator in another one. The work happens when a consumer, like `collect`, `count` or `for_each`, asks for items, one at a time, and each item goes through the whole chain before the next is pulled. So a chain does no more work than its consumer asks for. Write `runners.iter().map(...)` on a line by itself and nothing runs: the compiler warns "unused `Map` that must be used", with the note "iterators are lazy and do nothing unless consumed". Two tools make use of this:

- `take(n)` yields at most `n` items, then stops pulling from the iterator before it.
- `(from..)` is a range with no end: it counts up from `from`, as far as anything asks it to.

**There are three ways to go through a `Vec`.** A `for` loop picks one by what you give it, and each has a method:

- `for x in &v` borrows the items, like `v.iter()`: `x` is a `&T`.
- `for x in &mut v` borrows them to change them, like `v.iter_mut()`: `x` is a `&mut T`.
- `for x in v` moves the items out and uses up `v`, like `v.into_iter()`: `x` is a `T`.

Each function here needs a different one.

```rust
pub fn confirmed_bibs(runners: &[Runner], count: usize, mut confirmed: impl FnMut(&Runner) -> bool) -> Vec<u32>
pub fn free_bibs(runners: &[Runner], from: u32, count: usize) -> Vec<u32>
pub fn adjust_times(runners: &mut [Runner], seconds: u32)
pub fn finisher_names(runners: Vec<Runner>) -> Vec<String>
```

- `confirmed_bibs` gives the bibs of the first `count` runners, in bib order, that `confirmed` returns `true` for. Each call to `confirmed` is someone checking the finish-line video, so it must not be called once `count` runners are found. The tests count the calls with an `FnMut` closure, as Sale day's did.
- `free_bibs` gives the first `count` numbers, counting up from `from`, that no runner is wearing. A chain on `(from..)` without a `take` never finishes: the tests would hang until the runner stops them.
- `adjust_times` adds `seconds` to every finishing time, in place. A runner with no time still has none. `for_each(|x| ...)` is the consumer that runs a closure on every item.
- `finisher_names` gives the names of the runners with a time, in bib order. The starter's loop borrows the field and copies each name, although the field is dropped as soon as the function returns. The function owns the field, so it can move the names out instead. This stage also checks that `src/stretch3.rs` doesn't copy them: no `clone`, `cloned`, `to_owned` or `to_string`.

```rust
let mut checks = 0;
confirmed_bibs(&field, 2, |r| { checks += 1; r.seconds.is_some() })   // [101, 103], and checks is 3
free_bibs(&field, 100, 3)                // [100, 108, 109]
adjust_times(&mut field, 7)              // bib 101's time goes from Some(1865) to Some(1872)
finisher_names(field)                    // ["Ana Lima", "Cara Doyle", "Dev Patel", "Eve Marsh", "Gus Moreno"]
```

Errors you may meet. Passing `confirmed` straight to `filter` gives E0277, "expected an `FnMut(&&Runner)` closure, found `impl FnMut(&Runner) -> bool`": `filter` hands its closure a `&&Runner`, so wrap the call in a closure of your own. Changing times through `iter()` gives E0596, "cannot borrow `runner.seconds` as mutable, as it is behind a `&` reference". Taking names out through `iter()` gives E0507, "cannot move out of `runner.name` which is behind a shared reference". Its help suggests cloning the value; that's the one suggestion not to take here, because the fix is to iterate in a way that hands you the runners themselves.

The tests already pass with the starter's code. The stage is done when `src/stretch3.rs` has no loops left and doesn't copy the names.
