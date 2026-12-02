You're writing the search engine behind a "find in document" feature. Documents can be large and searches are frequent, so the library has one rule: never copy text you could point at. Results are slices of the caller's own text, and a new `String` is only built when the output really differs from the input. The tests check this by comparing addresses, so a copy with the right characters in it won't pass.

<!-- stage: core -->
Implement the three functions in `src/lib.rs`. The signatures are given, lifetimes included:

```rust
pub fn find_all<'a>(text: &'a str, needle: &str) -> Vec<&'a str>
pub fn first_line_with<'a>(text: &'a str, needle: &str) -> Option<&'a str>
pub fn offset_of(text: &str, part: &str) -> Option<usize>
```

Read the first two carefully before you start. With two reference parameters the compiler can't guess which one the result borrows from, so the signature has to say: `'a` appears on `text` and on the result, and not on `needle`. The result is tied to the text alone, and a caller is free to drop the needle straight after the call.

- `find_all` returns every occurrence of `needle` in `text`, left to right, each one a slice of `text`. Matches don't overlap: `"aa"` occurs twice in `"aaaaa"`. An empty needle finds nothing.
- `first_line_with` returns the first line that contains `needle`, without its line ending, or `None`.
- `offset_of` answers "is `part` a piece of `text`?" by looking at memory, not characters. If `part` lies inside `text`'s bytes, return the byte offset where it starts. If it is a separate string, even one with identical contents, return `None`. This is how the tests prove nothing was copied.

```rust
let text = String::from("the tide comes in, the tide goes out");
let found = find_all(&text, "tide");            // ["tide", "tide"]
offset_of(&text, found[1]);                     // Some(23)
offset_of(&text, &String::from("tide"));        // None: equal, but not a slice of `text`
first_line_with("one\ntwo tides\nthree", "tide");   // Some("two tides")
```

<!-- stage: stretch1 -->
Searching for the same needle in many texts calls for a type. Write a `Highlighter` that holds its needle as a `&str`, not a `String`. A struct that stores a reference needs a lifetime parameter, and this time the annotations are yours to write.

Here are the shapes, with every lifetime left out. Some of them won't compile as written, and some will compile but mean the wrong thing:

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
- `needle()` returns the original needle. The returned `&str` stays valid for as long as the needle itself does, even after the highlighter has been dropped.
- `matches` returns the same thing `find_all` would, as slices of `text`. The result borrows from `text` only, so it also stays valid after the highlighter has been dropped.

The last two are where the compiler's default guess (anything returned from a `&self` method borrows from `self`) is too cautious, and you have to overrule it.

```rust
let text = String::from("tide after tide");
let found = {
    let highlighter = Highlighter::new("tide");
    highlighter.matches(&text)
};                      // highlighter is gone...
found.len();            // ...and the two matches are still usable
```

<!-- stage: stretch2 -->
Now the highlighting. Add a second constructor and a `highlight` method. As before, the lifetimes are yours to add:

```rust
impl Highlighter {
    pub fn with_markers(needle: &str, open: &str, close: &str) -> Highlighter
    pub fn highlight(&self, text: &str) -> Cow<str>
}
```

- `with_markers` builds a highlighter that puts `open` before every match and `close` after it. The markers are borrowed, like the needle. `Highlighter::new(needle)` keeps working and uses `"["` and `"]"`.
- `highlight` returns `text` with every match wrapped in the markers.
- Most text most of the time contains no match, and then there is nothing to build. In that case return `Cow::Borrowed` holding the very `text` that was passed in. Only when at least one match is found do you build a new `String` and return `Cow::Owned`. An empty needle matches nothing.
- The result borrows from `text` at most: it must stay usable after the highlighter, the needle and the markers have all gone.

`Cow` is `std::borrow::Cow`.

```rust
let highlighter = Highlighter::new("tide");
highlighter.highlight("the tide comes in");   // Cow::Owned("the [tide] comes in")
highlighter.highlight("dry land");            // Cow::Borrowed("dry land"), no allocation

let html = Highlighter::with_markers("tide", "<mark>", "</mark>");
html.highlight("tide");                       // "<mark>tide</mark>"
```

<!-- stage: stretch3 -->
The app wants a running total across all its highlighters: how many searches, how many matches. Add this type as written:

```rust
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub searches: usize,
    pub matches: usize,
}
```

and one more builder method on `Highlighter`:

```rust
pub fn with_stats(self, stats: &Rc<RefCell<Stats>>) -> Self
```

- `with_stats` gives the highlighter its own handle on the shared `Stats` (a clone of the `Rc`, not of the `Stats`) and returns the highlighter. Several highlighters can be given the same one.
- From then on, every call to `highlight` adds 1 to `searches` and the number of matches it found to `matches`. A search that finds nothing still counts as a search.
- `highlight` keeps its signature. It still takes `&self`, and a shared reference can't normally change anything, which is exactly why the stats sit inside a `RefCell`.
- A highlighter that was never given stats works as before. `matches` doesn't record anything.

`Rc` is `std::rc::Rc` and `RefCell` is `std::cell::RefCell`.

```rust
let stats = Rc::new(RefCell::new(Stats::default()));
let tide = Highlighter::new("tide").with_stats(&stats);
let moon = Highlighter::new("moon").with_stats(&stats);

tide.highlight("tide after tide");
moon.highlight("tide after tide");
*stats.borrow();    // Stats { searches: 2, matches: 2 }
```
