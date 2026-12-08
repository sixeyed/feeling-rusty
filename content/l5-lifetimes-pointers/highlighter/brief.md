You're writing the search engine behind a "find in document" feature. Documents can be large and searches are frequent, so the library has one rule: never copy text you could point at. Results are slices of the caller's own text, and a new `String` is only built when the output really differs from the input. The tests check this by comparing addresses, so a copy with the right characters in it won't pass. This is the last challenge of Level 5: the lifetimes from Phrase book and Timetable, Timetable's `Cow`, and Band practice's `Rc` and `RefCell`, used together in one small library.

<!-- stage: core -->
Implement the four functions in `src/lib.rs`. The signatures are given, lifetimes included:

```rust
pub fn find_all<'t>(text: &'t str, needle: &str) -> Vec<&'t str>
pub fn first_line_with<'t>(text: &'t str, needle: &str) -> Option<&'t str>
pub fn find_first<'t, 'n>(text: &'t str, needles: &[&'n str]) -> Option<(&'n str, &'t str)>
pub fn offset_of(text: &str, part: &str) -> Option<usize>
```

`'t` is the text's lifetime and `'n` is a needle's; from stretch 1, `'a` is the struct's. The first two are Phrase book's `translate` again: the answer borrows from `text`, and the needle only has to last for the call. `find_first` names two lifetimes, `<'t, 'n>`, because its answer comes from two places: the needle is one of the caller's strings, valid for `'n`, and the match is a slice of `text`, valid for `'t`, so a caller can keep either after the other has gone. The list itself only has to last for the call: the needle is copied out of it, as Timetable's `next_stop` copied a `&'a str` out of a `Departure`.

- `find_all` returns every occurrence of `needle` in `text`, left to right, each one a slice of `text`. Matches don't overlap: `"aa"` occurs twice in `"aaaaa"`. An empty needle finds nothing.
- `first_line_with` returns the first line that contains `needle`, without its line ending, or `None`.
- `find_first` finds whichever of `needles` occurs earliest in `text` and returns that needle, with its match. "Earliest" is by where the match starts; if two needles match at the same place, the one listed first wins. An empty needle never matches. No match, or no needles, gives `None`.
- `offset_of` is the address check from Timetable's tests, `lies_inside`, with an answer: if `part` lies inside `text`'s bytes, the byte offset where it starts; if it is a separate string, even one with identical contents, `None`. The tests use it to prove nothing was copied.

```rust
let text = String::from("the tide comes in, the tide goes out");
let found = find_all(&text, "tide");            // ["tide", "tide"]
offset_of(&text, found[1]);                     // Some(23)
offset_of(&text, &String::from("tide"));        // None: equal, but not a slice of `text`
first_line_with("one\ntwo tides\nthree", "tide");   // Some("two tides")
find_first(&text, &["goes", "comes", "moon"]);  // Some(("comes", "comes")): at 9, before "goes" at 28
find_first(&text, &["tide", "ti"]);             // Some(("tide", "tide")): a tie at 4, "tide" is listed first
```

<!-- stage: stretch1 -->
Searching for the same needle in many texts calls for a type. Write a `Highlighter` that holds its needle as a `&str`, not a `String`, so it takes a lifetime parameter, declared and used as Timetable's `Departure<'a>` did, with an `impl<'a>` block for its methods. The annotations are yours to write. Here are the shapes, with every lifetime left out:

```rust
pub struct Highlighter { /* the needle, as a &str */ }

impl Highlighter {
    pub fn new(needle: &str) -> Highlighter
    pub fn needle(&self) -> &str
    pub fn matches(&self, text: &str) -> Vec<&str>
}
```

What the annotations must say:

- A `Highlighter` borrows the needle it was created with, and can't outlive it. No copy of the needle is made.
- `needle()` returns the original needle, valid for as long as the needle itself is, even after the highlighter has been dropped.
- `matches` returns what `find_all` would, as slices of `text`. The result borrows from `text` only, so it stays valid after the highlighter has been dropped, and after the needle has been dropped too.

Each call involves three lifetimes: the needle's, the borrow of `self`, and the text's. The errors for mixing them up are the ones Timetable and Phrase book's `first_unknown` gave (E0106, E0726, "lifetime may not live long enough", E0597 "`highlighter` does not live long enough"), plus one new one. The struct's `'a` is in scope in every method: put it on `text` and on the result of `matches`, and the library compiles, but the test that drops the needle before using the matches fails with **E0597** "`needle` does not live long enough".

```rust
let text = String::from("tide after tide");
let found = {
    let needle = String::from("tide");
    let highlighter = Highlighter::new(&needle);
    highlighter.matches(&text)
};                      // the highlighter and the needle are gone...
found.len();            // ...and the two matches are still usable
```

<!-- stage: stretch2 -->
Now the highlighting. Add a second constructor and a `highlight` method. As before, the shapes leave the lifetimes out and the annotations are yours:

```rust
impl Highlighter {
    pub fn with_markers(needle: &str, open: &str, close: &str) -> Highlighter
    pub fn highlight(&self, text: &str) -> Cow<str>
}
```

- `with_markers` builds a highlighter that puts `open` before every match and `close` after it. The markers are borrowed, like the needle. `Highlighter::new(needle)` keeps working and uses `"["` and `"]"`.
- `highlight` returns `text` with every match wrapped in the markers.
- Most text contains no match, and then there is nothing to build: return `Cow::Borrowed` holding the very `text` that was passed in. Only when at least one match is found do you build a new `String` and return `Cow::Owned`. An empty needle matches nothing. That's Timetable's `tidy_name` rule, and the tests check it the same way, with `matches!` and with the borrowed text's address.
- The result borrows from `text` at most: it must stay usable after the highlighter, the needle and the markers have all gone.

Write the `Cow`'s lifetime out, as `tidy_name` did. Left out, rule 3 gives it `self`'s lifetime, and returning `Cow::Borrowed(text)` fails with "lifetime may not live long enough". Give it the struct's `'a` and you meet `matches`' E0597 again, "`needle` does not live long enough".

```rust
let highlighter = Highlighter::new("tide");
highlighter.highlight("the tide comes in");   // Cow::Owned("the [tide] comes in")
highlighter.highlight("dry land");            // Cow::Borrowed("dry land"), no allocation

let html = Highlighter::with_markers("tide", "<mark>", "</mark>");
html.highlight("tide");                       // "<mark>tide</mark>"
```

<!-- stage: stretch3 -->
The app wants a running total across all its highlighters: how many searches, how many matches, and what was searched for last. Add this type as written:

```rust
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Stats {
    pub searches: usize,
    pub matches: usize,
    pub last_needle: Option<String>,
}
```

and one more builder method on `Highlighter`:

```rust
pub fn with_stats(self, stats: &Rc<RefCell<Stats>>) -> Self
```

- `with_stats` gives the highlighter its own handle on the shared `Stats` (a clone of the `Rc`, not of the `Stats`) and returns the highlighter. Several highlighters can be given the same one.
- From then on, every call to `highlight` adds 1 to `searches`, adds the number of matches it found to `matches`, and sets `last_needle` to its needle. A search that finds nothing still counts as a search and still sets `last_needle`, though it returns early with the borrowed text.
- `highlight` keeps its signature, `&self` included: the stats change through the `RefCell`, as Band practice's members changed their set list.
- A highlighter that was never given stats works as before. `matches` doesn't record anything.

`Stats` holds a `String`, and Band practice's `Cell` is a poor fit: its `get` needs a `Copy` value, which `Stats` isn't, so every change would mean taking the whole `Stats` out and putting it back. A `RefCell` lends the `Stats` out in place, so one `borrow_mut()` makes all three changes. The struct now borrows some things and shares ownership of another: the stats add no lifetime to it, and stay usable after every highlighter, and every needle, that fed them has gone. That's why `last_needle` is a `String` of its own and not a `&str`.

`with_stats` takes `self` by value, changes it and hands it back. To assign to one of its fields, the parameter must be written `mut self`; without it you get **E0594** "cannot assign to `self.stats`, as `self` is not declared as mutable".

```rust
let stats = Rc::new(RefCell::new(Stats::default()));
let tide = Highlighter::new("tide").with_stats(&stats);
let moon = Highlighter::new("moon").with_stats(&stats);

tide.highlight("tide after tide");
moon.highlight("tide after tide");
*stats.borrow();    // Stats { searches: 2, matches: 2, last_needle: Some("moon") }
```
