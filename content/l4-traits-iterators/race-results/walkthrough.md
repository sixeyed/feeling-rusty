<!-- stage: core -->
Every loop in the starter had the same four parts: a slice to go through, an `if` that decides what's kept, a value that's pushed, and a `Vec` that's returned. A chain writes those four parts as four steps, in the order the data flows through them.

```rust
pub fn finishers(runners: &[Runner]) -> impl Iterator<Item = &Runner> {
    runners.iter().filter(|runner| runner.seconds.is_some())
}

pub fn non_finishers(runners: &[Runner]) -> Vec<u32> {
    runners
        .iter()
        .filter(|runner| runner.seconds.is_none())
        .map(|runner| runner.bib)
        .collect()
}

pub fn club_runners(runners: &[Runner], club: &str) -> Vec<Runner> {
    runners
        .iter()
        .filter(|runner| runner.club == club)
        .cloned()
        .collect()
}

pub fn times_under(times: &[u32], limit: u32) -> Vec<u32> {
    times.iter().copied().filter(|&time| time < limit).collect()
}
```

`iter()` yields references, `&Runner` and `&u32`, because the slice is only borrowed. `filter` doesn't take the item from you, so its closure gets a reference to it: a `&&Runner` or a `&&u32`. Field access looks through any number of references, which is why `runner.club == club` just works, but `<` on a number doesn't: hence `|&time|`, a pattern that takes one `&` off, after `copied` has taken off the other.

`cloned()` is the step that `club_runners` needs to give owned `Runner`s back. Writing `.map(|runner| runner.clone())` says the same thing, and clippy points you to `cloned`. Level 3's Door list promised this: `list.difference(inside).cloned().collect()` is the same pattern on a set.

`finishers` no longer allocates. It returns the chain itself, unrun, and the caller chooses: `count()` goes through it without building anything, and `next()` stops at the first finisher. That's why the tests call methods on it, and why the core didn't compile until the signature changed.

Is the chain slower than the loop? No. Each adapter is a small struct, and the compiler generates a version of `filter` and `map` for each closure, as it did for Sale day's `impl Fn` parameters. In an optimised build, the calls are inlined, and a chain like `non_finishers` usually compiles to much the same machine code as the loop it replaced.

<!-- stage: stretch1 -->
Each of these loops kept something as it went: the best so far, a found flag, an all-clear flag, two running totals. Each consumer keeps that state for you, and the ones that can stop early do.

```rust
use crate::{finishers, Runner};

pub fn winner(runners: &[Runner]) -> Option<&Runner> {
    finishers(runners).min_by_key(|runner| runner.seconds)
}

pub fn find_runner(runners: &[Runner], bib: u32) -> Option<&Runner> {
    runners.iter().find(|runner| runner.bib == bib)
}

pub fn club_all_finished(runners: &[Runner], club: &str) -> bool {
    runners
        .iter()
        .filter(|runner| runner.club == club)
        .all(|runner| runner.seconds.is_some())
}

pub fn average_time(times: impl Iterator<Item = u32>) -> Option<u32> {
    let (total, count) = times.fold((0, 0), |(total, count), time| (total + time, count + 1));
    total.checked_div(count)
}
```

`winner` is where the core's `impl Iterator` pays off: `finishers` hands over its lazy chain and `min_by_key` consumes it. The filter matters. `Option` orders `None` before every `Some`, so `min_by_key(|r| r.seconds)` over the whole field would crown a runner who never finished. And the tie: `min_by_key` returns the first of several equal minimums, which is the rule the brief asked for. `max_by_key` returns the *last* of several equal maximums, so `max_by_key(|r| Reverse(r.seconds))` gives Eve the race, and the dead-heat test fails.

`find` and `all` both stop at the first item that settles the answer, just as the starter's `return` did. `all` on no items is `true`: a club with nobody running has nobody who didn't finish.

`average_time` is the one none of the named consumers fit. It needs two numbers, and an iterator can only be gone through once, so `sum` then `count` is the E0382. `fold` carries any value you like through the items; here it's a tuple, taken apart by the closure's pattern and rebuilt each time. You could `collect` into a `Vec` and take its `sum` and `len`, at the cost of building a `Vec` just to measure it.

Also worth knowing: `count()` and `sum()` give the number and the total of the items, `any` is `all`'s partner for "at least one", and `position` is `find` that gives the index. Level 3's Print room said `pages_waiting` would become `self.queue.iter().map(|job| job.pages).sum()`: that's `sum` with the return type telling it what to add up into.

<!-- stage: stretch2 -->
Every function here is a core-style chain, and every one ends in `collect`. What differs is what it builds, and `collect` builds any type that implements `FromIterator` for the items it's given.

```rust
pub fn names_by_bib(runners: &[Runner]) -> HashMap<u32, &str> {
    runners
        .iter()
        .map(|runner| (runner.bib, runner.name.as_str()))
        .collect()
}

pub fn club_count(runners: &[Runner]) -> usize {
    runners
        .iter()
        .map(|runner| runner.club.as_str())
        .collect::<HashSet<_>>()
        .len()
}

pub fn results_sheet(runners: &[Runner]) -> String {
    runners
        .iter()
        .filter_map(|runner| {
            runner
                .seconds
                .map(|seconds| format!("{} {} {}\n", runner.bib, runner.name, clock(seconds)))
        })
        .collect()
}

pub fn parse_times(entries: &[&str]) -> Result<Vec<u32>, BadTime> {
    entries
        .iter()
        .map(|entry| entry.parse().map_err(|_| BadTime(entry.to_string())))
        .collect()
}
```

`HashMap` implements `FromIterator<(K, V)>`, so a chain of pairs collects into a map. If two pairs had the same key, the later would win, as with `insert`. The names are `&str`s borrowed from the field, so nothing is cloned.

In `club_count` the set is a stepping stone: the function returns its `len()`, so no return type names it, and the turbofish does. `HashSet<_>` names the collection and lets the compiler fill in `&str`. `let clubs: HashSet<&str> = ...;` then `clubs.len()` works as well.

`String` implements `FromIterator<String>`, joining the pieces end to end. `filter_map` with `Option::map` inside keeps a line for each runner with a time and skips the rest, without an `unwrap`.

`parse_times` is the surprise. `Result<Vec<u32>, BadTime>` implements `FromIterator<Result<u32, BadTime>>`: `collect` pulls items until one is an `Err`, stops there and returns it, or returns `Ok` with every value. That's exactly what the starter's `?` in a loop did. The `parse()` call needs no turbofish either: the return type says the values are `u32`s, and inference carries that back through `collect` to `parse`.

<!-- stage: stretch3 -->
The first two functions are about laziness, the last two about what an iterator hands out.

```rust
pub fn confirmed_bibs(
    runners: &[Runner],
    count: usize,
    mut confirmed: impl FnMut(&Runner) -> bool,
) -> Vec<u32> {
    runners
        .iter()
        .filter(|runner| confirmed(runner))
        .take(count)
        .map(|runner| runner.bib)
        .collect()
}

pub fn free_bibs(runners: &[Runner], from: u32, count: usize) -> Vec<u32> {
    (from..)
        .filter(|&bib| runners.iter().all(|runner| runner.bib != bib))
        .take(count)
        .collect()
}

pub fn adjust_times(runners: &mut [Runner], seconds: u32) {
    runners
        .iter_mut()
        .filter_map(|runner| runner.seconds.as_mut())
        .for_each(|time| *time += seconds);
}

pub fn finisher_names(runners: Vec<Runner>) -> Vec<String> {
    runners
        .into_iter()
        .filter(|runner| runner.seconds.is_some())
        .map(|runner| runner.name)
        .collect()
}
```

`collect` asks `map` for an item, `map` asks `take`, `take` asks `filter`, and `filter` pulls runners until `confirmed` says yes. Once `take` has handed over `count` items, it returns `None` without asking `filter` again, so `confirmed` is never called for the rest of the field. Collecting every confirmed runner and then truncating gives the same bibs, but calls `confirmed` seven times, and the test's counter catches it. The order of the steps matters too: `take` before `filter` would check only the first `count` runners.

`free_bibs` goes further: `(from..)` never ends on its own, and the chain is only safe because `take` stops pulling. Collect it without `take` and it would count until the numbers ran out.

A `for` loop calls `IntoIterator::into_iter` on whatever it's given. For `&v` that's `v.iter()`, for `&mut v` it's `v.iter_mut()`, and for `v` it's `v.into_iter()`. `adjust_times` needs `&mut u32`s to change times in place; `as_mut` turns each `&mut Option<u32>` into an `Option<&mut u32>`. `for_each` is a consumer, so it runs the chain; a `map` there would do nothing at all, which is the "unused `Map`" warning. Banning loops is this exercise's rule, not a style rule: when the body of a loop has side effects, like changing a time, a `for` loop over `runners.iter_mut()` or over a chain is normal Rust, and many developers prefer it to `for_each`.

`finisher_names` owns the field, so `into_iter()` hands out each `Runner` by value and `runner.name` moves out, no clone needed. The starter's `&runners` with `runner.name.clone()` gives the same names, but copies every one while the field is thrown away anyway, which is why this stage checks the file for copies. When E0507 suggests cloning, it's worth asking first whether you could own the value instead.
