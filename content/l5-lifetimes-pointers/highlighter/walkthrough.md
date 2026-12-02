<!-- stage: core -->
A `&str` is a pointer and a length. A slice of a string is another pointer and length, aimed at the same bytes. So "return the matches without copying" just means returning `&str`s that point into `text`, and the standard library's search methods already do that.

```rust
pub fn find_all<'a>(text: &'a str, needle: &str) -> Vec<&'a str> {
    if needle.is_empty() {
        return Vec::new();
    }
    text.matches(needle).collect()
}

pub fn first_line_with<'a>(text: &'a str, needle: &str) -> Option<&'a str> {
    text.lines().find(|line| line.contains(needle))
}

pub fn offset_of(text: &str, part: &str) -> Option<usize> {
    let text_start = text.as_ptr() as usize;
    let part_start = part.as_ptr() as usize;
    let inside =
        part_start >= text_start && part_start + part.len() <= text_start + text.len();
    inside.then(|| part_start - text_start)
}
```

The lifetimes are the real subject. A lifetime annotation doesn't make anything live longer. It describes a relationship so the compiler can check callers: "the references in the result are valid for as long as `text` is borrowed". When a function has a single reference parameter the compiler assumes that relationship for you (lifetime elision). With two, it refuses to guess, and `fn find_all(text: &str, needle: &str) -> Vec<&str>` is an error.

The lazy fix is to put `'a` on everything: `text: &'a str, needle: &'a str`. That compiles, and it tells callers something false, namely that the result might borrow from the needle. They'd then have to keep the needle alive as long as the matches, and the test that builds its needle in an inner block wouldn't compile. Annotate only what's true. The body confirms it: `text.matches(needle)` yields slices of `text`, and the compiler would reject the function if you tried to return a piece of `needle` under this signature.

`matches` skips past each match before looking for the next, which gives the non-overlapping behaviour. An empty needle is a different matter: it matches at every position in the text, which is no use to anyone, so that case is handled first. If you wrote the search by hand with `find` in a loop, that's fine and it's good practice; you'll do exactly that in stretch 2.

`offset_of` compares addresses as plain numbers. Casting a pointer to `usize` is safe; only *dereferencing* a raw pointer needs `unsafe`. `bool::then` turns a condition into an `Option`. An `if`/`else` returning `Some` or `None` reads just as well.

`offset_of` needs no annotations at all: it returns a number, so nothing in the result borrows from anything.

<!-- stage: stretch1 -->
A struct that stores a reference has to promise it won't outlive what it points at. The lifetime parameter is that promise: `Highlighter<'a>` holds a `&'a str`, so no `Highlighter<'a>` value can exist once `'a` has ended.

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

Elision has a rule for methods: if there's a `&self`, every unannotated reference in the return type gets `self`'s lifetime. That is usually right, and here it is wrong twice.

`fn needle(&self) -> &str` compiles, but it means "the result is valid while the highlighter is borrowed". The truth is better than that: the needle was valid for `'a` before the highlighter existed and stays valid after it's gone. Writing `-> &'a str` passes the stronger guarantee on to callers. Returning `self.needle` works because `&'a str` is `Copy`: you hand out a copy of the reference that is stored in the struct.

`fn matches(&self, text: &str) -> Vec<&str>` doesn't even compile. The compiler assumes the result borrows from `self`, sees you returning slices of `text`, and reports that the lifetime "may not live long enough". Declaring `'t` on the method and using it on `text` and on the result states the real relationship. `self` isn't mentioned, so the result is free of it.

Why not store a `String`? It would be simpler: no lifetime parameter at all. It costs an allocation per highlighter and makes `needle()` borrow from `self` for real. For a short-lived helper built around text that already exists, borrowing is the natural design. If the highlighter had to be stored somewhere long-term, or sent to another thread, owning the needle would be the better trade.

<!-- stage: stretch2 -->
`highlight` has a split personality. When there are matches it must build new text, which has to be an owned `String`. When there are none, the answer is the input, and copying it would be waste. `Cow<'t, str>` ("clone on write") is an enum for exactly this: `Borrowed(&'t str)` or `Owned(String)`. It dereferences to `&str` either way, so callers can use it without caring which they got, and `into_owned()` gives them a `String` if they need one.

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

The lifetime in `Cow<'t, str>` belongs to the borrowed variant, and it follows the same reasoning as `matches`: the result may point at `text`, never at `self`. The markers and the needle are copied *into* the new `String`, so the owned variant borrows from nothing.

All three stored references share `'a`. Each argument may really live for a different length of time; the compiler picks an `'a` that all three cover. Separate parameters (`'n`, `'o`, `'c`) would be legal and would buy nothing here. `new` passes string literals, which are `&'static str` and satisfy any lifetime.

Counting first means the no-match path allocates nothing at all (apart from the temporary `Vec` in `matches`, which is empty and so never touches the heap). Knowing the count also lets `String::with_capacity` reserve the exact final size, so the string never has to grow. The loop then walks `rest` forward: everything before the match, the markers around it, and on to what follows. Because `matches` returns nothing for an empty needle, the loop is never reached with one, which matters: `find("")` succeeds at position 0 forever.

The common wrong answers: returning `Cow::Owned(text.to_string())` when nothing matched, which has the right characters and fails the address test; and returning `String` always, the simple API that makes every caller pay for the rare case. `text.replace(...)` would do the marking in one line but always allocates, so you'd still need the check in front of it.

<!-- stage: stretch3 -->
The requirement sounds small and breaks two of Rust's defaults at once. A value has one owner, but here several highlighters and the caller all need the same `Stats`. And `&self` means read-only, but `highlight` must update a counter.

`Rc<RefCell<Stats>>` answers both, one layer each. `Rc` (reference counted) allows many owners: cloning an `Rc` copies a pointer and adds one to a count, and the `Stats` is dropped when the count reaches zero. But `Rc` only ever gives out shared access. `RefCell` goes inside to restore mutability: it enforces "one writer or many readers" while the program runs, not when it compiles.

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
        }
        if count == 0 {
            return Cow::Borrowed(text);
        }
        // ... build the marked-up String exactly as in the previous stage
    }
}
```

(`with_markers` gains `stats: None`; nothing else changes.)

`Rc::clone(stats)` is written that way, not `stats.clone()`, by convention: it makes it obvious at a glance that this is the cheap handle copy and not a deep copy of the data. The `strong_count` test watches the count go 1, 3, and back to 1 as highlighters are created and dropped.

`borrow_mut()` returns a guard. While it's alive, any other `borrow()` or `borrow_mut()` on the same `RefCell` panics. That's the price of moving the check to run time, so keep guards short-lived. Here the guard lives only inside the `if let` block and is released before the function does anything else. Holding one across a call into other code that might touch the same stats is the classic way to earn an "already borrowed" panic.

Why not plain references, as in the earlier stages? A `&mut Stats` in each highlighter is impossible, because there can only be one `&mut` at a time. A `&RefCell<Stats>` would work, at the cost of a second lifetime on the struct; `Rc` removes the question of who must outlive whom.

There's a lighter tool for simple cases. `Cell<usize>` allows `get` and `set` through a shared reference with no guard and no possible panic, because it only copies values in and out. `RefCell` is the general answer for when you need a real `&mut` to the contents. Neither can cross threads: `Arc` and `Mutex` arrive at level 6.
