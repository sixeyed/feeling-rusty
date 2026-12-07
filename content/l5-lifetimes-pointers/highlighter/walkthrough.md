<!-- stage: core -->
`find_all` and `first_line_with` are Phrase book applied: `str::matches` and `str::lines` hand out slices of `text`, nothing is copied, and nothing in the result comes from `needle`, so it needs no name. `offset_of` is Timetable's `lies_inside` with the offset added. `find_first` is the new one.

```rust
pub fn find_all<'t>(text: &'t str, needle: &str) -> Vec<&'t str> {
    if needle.is_empty() {
        return Vec::new();
    }
    text.matches(needle).collect()
}

pub fn first_line_with<'t>(text: &'t str, needle: &str) -> Option<&'t str> {
    text.lines().find(|line| line.contains(needle))
}

pub fn find_first<'t, 'n>(text: &'t str, needles: &[&'n str]) -> Option<(&'n str, &'t str)> {
    let (at, needle) = needles
        .iter()
        .filter(|needle| !needle.is_empty())
        .filter_map(|&needle| text.find(needle).map(|at| (at, needle)))
        .min_by_key(|&(at, _)| at)?;
    Some((needle, &text[at..at + needle.len()]))
}

pub fn offset_of(text: &str, part: &str) -> Option<usize> {
    let text_start = text.as_ptr() as usize;
    let part_start = part.as_ptr() as usize;
    let inside = part_start >= text_start && part_start + part.len() <= text_start + text.len();
    inside.then(|| part_start - text_start)
}
```

Written with no lifetimes, `find_first` gets E0106, whose help says the signature doesn't say whether the result "is borrowed from `text` or one of `needles`'s 2 lifetimes", and suggests `'a` on all three: the text, the list and the needles in it. That compiles, and it's Phrase book's `easier`: one name means the answer might come from any of them, so it's only valid while all of them are. The tests then fail to compile five times, for two reasons.

The text and the needles: a test keeps a match after its needles have gone, and another keeps a needle after the text has gone, and they fail with E0597 "`tide` does not live long enough" and "`text` does not live long enough". Each half of the answer comes from one place, so each half gets that place's name, `'t` or `'n`.

The list and the needles: `&'n [&'n str]` says the needle is borrowed from the list itself. The test that passes a temporary array gets E0716 "temporary value dropped while borrowed", and the test that builds its list in a block and uses the needle after it gets E0597 "`needles` does not live long enough". (With all-`'a`, the other block test gets that E0597 too: five.) The list only has to last for the call, so its lifetime is left out. The `|&needle|` pattern copies each `&'n str` out of it, as reading `self.destination` through a short `&self` gave Timetable's `next_stop` a `&'a str`.

`min_by_key` returns the first of equal minimums, which is the tie rule. Two wrong answers the tests catch: the first needle in the list that occurs anywhere, and a forgotten empty needle, which `find` reports at 0, so it would win every time.

<!-- stage: stretch1 -->
The struct and the `impl` line are Timetable's. The stage is in the two return types.

```rust
pub struct Highlighter<'a> {
    needle: &'a str,
}

impl<'a> Highlighter<'a> {
    pub fn new(needle: &'a str) -> Self {
        Highlighter { needle }
    }

    pub fn needle(&self) -> &'a str {
        self.needle
    }

    pub fn matches<'t>(&self, text: &'t str) -> Vec<&'t str> {
        find_all(text, self.needle)
    }
}
```

There are three lifetimes in play in this small type, and the stage is about keeping them apart:

- `'a`: how long the needle lives
- the anonymous lifetime of `&self`: how long this particular borrow of the highlighter lasts, which is often a single statement
- `'t`: how long the text being searched lives

`needle()` is Timetable's `next_stop`. `-> &str` compiles, and rule 3 makes it promise less than the truth: the needle was valid before the highlighter existed and stays valid after it's gone. `-> &'a str` passes that on, and returning `self.needle` copies the stored reference out.

`matches` is Phrase book's `first_unknown` on a struct that now has a lifetime of its own, and that's where the trap is. `'a` is in scope in every method, so `text: &'a str` and `-> Vec<&'a str>` look tidy and compile. They say the text is borrowed for the needle's lifetime and the matches are only good for as long as the needle is. Every test where the needle outlives the matches passes. The one that makes its needle from a `String` in a block and uses the matches after it doesn't: E0597 "`needle` does not live long enough". The needle and the text are separate inputs, and the matches come from one of them, so the method declares `'t` for that one and says nothing about `self` or `'a`. With `'t` written down, the body can only compile if what it returns really is a slice of `text`.

Storing a `String` instead would remove the lifetime parameter, cost an allocation per highlighter, and make `needle()` really borrow from `self`. For a short-lived helper built around text that already exists, borrowing is the natural design. A highlighter kept for the life of the program, or handed to another thread at Level 6, would own its needle.

<!-- stage: stretch2 -->
`highlight` is Timetable's `tidy_name` on a method: borrowed when nothing changes, owned when something does.

```rust
pub struct Highlighter<'a> {
    needle: &'a str,
    open: &'a str,
    close: &'a str,
}

impl<'a> Highlighter<'a> {
    pub fn new(needle: &'a str) -> Self {
        Self::with_markers(needle, "[", "]")
    }

    pub fn with_markers(needle: &'a str, open: &'a str, close: &'a str) -> Self {
        Highlighter {
            needle,
            open,
            close,
        }
    }

    pub fn highlight<'t>(&self, text: &'t str) -> Cow<'t, str> {
        let count = self.matches(text).len();
        if count == 0 {
            return Cow::Borrowed(text);
        }

        let extra = count * (self.open.len() + self.close.len());
        let mut marked = String::with_capacity(text.len() + extra);
        let mut rest = text;
        while let Some(at) = rest.find(self.needle) {
            let (before, from_match) = rest.split_at(at);
            let (found, after) = from_match.split_at(self.needle.len());
            marked.push_str(before);
            marked.push_str(self.open);
            marked.push_str(found);
            marked.push_str(self.close);
            rest = after;
        }
        marked.push_str(rest);
        Cow::Owned(marked)
    }
}
```

The `String` is built from pieces of the text and from the markers, and both are copied into it, so the owned variant borrows from nothing, and only the borrowed variant needs a lifetime. It can only be `text`, so `Cow<'t, str>` follows the same reasoning as `matches`, and `'a`, the needle's and the markers', appears nowhere in the result.

All three stored references share `'a`. Each argument may really live for a different length of time; the compiler picks an `'a` that all three cover, as `easier`'s one name did in Phrase book. Separate parameters (`'n`, `'o`, `'c`) would be legal, and would only matter to a caller who kept `needle()`'s answer after the markers had gone: `highlight`'s result borrows from none of them. `new` passes string literals, which are `&'static str` and satisfy any lifetime.

Counting first means the no-match path allocates nothing at all (the empty `Vec` from `matches` never touches the heap). Knowing the count also lets `String::with_capacity` reserve the exact final size. The loop walks `rest` forward: everything before the match, the markers around it, and on to what follows. Because `matches` returns nothing for an empty needle, the loop is never reached with one, which matters: `find("")` succeeds at position 0 forever.

The common wrong answers: `Cow::Owned(text.to_string())` when nothing matched, which has the right characters and fails the address test; and returning `String` always, which makes every caller pay for the rare case. `text.replace(...)` would do the marking in one line but always allocates, so it would still need the check in front of it.

<!-- stage: stretch3 -->
The `Option<Rc<RefCell<Stats>>>` field is Band practice's set list, made optional:

```rust
pub struct Highlighter<'a> {
    needle: &'a str,
    open: &'a str,
    close: &'a str,
    stats: Option<Rc<RefCell<Stats>>>,
}

impl<'a> Highlighter<'a> {
    pub fn with_stats(mut self, stats: &Rc<RefCell<Stats>>) -> Self {
        self.stats = Some(Rc::clone(stats));
        self
    }

    pub fn highlight<'t>(&self, text: &'t str) -> Cow<'t, str> {
        let count = self.matches(text).len();
        if let Some(stats) = &self.stats {
            let mut stats = stats.borrow_mut();
            stats.searches += 1;
            stats.matches += count;
            stats.last_needle = Some(self.needle.to_string());
        }
        if count == 0 {
            return Cow::Borrowed(text);
        }
        // ... build the marked-up String exactly as in the previous stage
    }
}
```

(`with_markers` gains `stats: None`; nothing else changes.)

The struct now holds two kinds of thing. The needle and the markers are borrowed, and `'a` ties every highlighter to them. The stats are owned, jointly, by every handle on them, so they need no lifetime, and the struct gets none from them. The two kinds don't constrain each other: a highlighter still can't outlive its needle, and the stats outlive every highlighter that fed them: one test reads the numbers afterwards, and the `strong_count` test watches the count go 1, 3, and back to 1.

Where the update goes matters because of stretch 2's early return. Put it on the owned path only, after the `if count == 0`, and a search that finds nothing isn't counted; that's the bug `a_search_that_finds_nothing_still_counts_as_a_search` catches. Updating the counts first and `last_needle` only on the owned path fails it too, and two more tests. The guard lives only inside the `if let` block, so the `RefCell` is free again before the function builds anything. Holding it across a call into code that might borrow the same stats is how Band practice's `suggest` panicked with "RefCell already mutably borrowed".

`last_needle` is why this is a `RefCell` and not Band practice's `Cell`. `Stats` holds a `String`, so it isn't `Copy`, and `Cell`'s `get`, which copies the value out, isn't available. `RefCell` lends the `Stats` out in place, so one guard makes all three changes, as one `borrow_mut()` changed Band practice's set list. The needle is copied into a `String` because the stats have no lifetime and outlive every needle they record; a `&'a str` would need `Stats<'a>`, tying the shared totals to one needle's lifetime. `Rc` and `RefCell` are for one thread; `Arc` and `Mutex` arrive at Level 6.
