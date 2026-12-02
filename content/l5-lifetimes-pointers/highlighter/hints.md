<!-- stage: core -->
You never need to build a `String` here. Every answer is a piece of `text`, so look for `str` methods that hand back pieces of the string they're called on. For `offset_of`, think about what a `&str` actually is underneath: where it starts in memory, and how long it is.

---

`str::find` returns the byte position of the first match and slicing (`&text[a..b]`) gives a `&str` that points into `text`; `str::matches` and `str::lines` do the whole job as iterators of such slices. For `offset_of`, `as_ptr()` gives the address of a string's first byte, and you can turn it into a number with `as usize`. No `unsafe` is needed just to compare addresses.

---

`find_all`: return an empty `Vec` if `needle.is_empty()`, otherwise `text.matches(needle).collect()`. `first_line_with`: `text.lines().find(|line| line.contains(needle))`. `offset_of`: take `text.as_ptr() as usize` and `part.as_ptr() as usize`; `part` is inside `text` when its start is at or after the text's start and its start plus `part.len()` is at or before the text's start plus `text.len()`. If so, the offset is the difference between the two starts.

<!-- stage: stretch1 -->
Begin with the struct on its own and let the compiler ask for what it needs. Then, for each method, ask one question: when the caller drops the highlighter, should the returned value still be usable? If yes, it mustn't borrow from `self`.

---

A struct holding a reference declares a lifetime, `struct Highlighter<'a>`, and uses it on the field. The impl block repeats it: `impl<'a> Highlighter<'a>`. The elision rules say that in a method taking `&self`, an unannotated returned reference borrows from `self`. To say something different, name the lifetime you mean: the struct's `'a`, or a fresh one declared on the method, like `fn matches<'t>(...)`.

---

The field is `needle: &'a str` and the constructor is `pub fn new(needle: &'a str) -> Self`. `needle` should be `pub fn needle(&self) -> &'a str`: the struct's lifetime, not the lifetime of the `&self` borrow. `matches` introduces its own: `pub fn matches<'t>(&self, text: &'t str) -> Vec<&'t str>`, and its body can simply call `find_all(text, self.needle)`.

<!-- stage: stretch2 -->
There are two different outcomes, and it's cheapest to know which one you're in before building anything. Then think about how to walk through the text once, copying the unchanged stretches and adding markers around each match.

---

`Cow<'t, str>` is an enum with two variants: `Cow::Borrowed(&'t str)` and `Cow::Owned(String)`. Its lifetime is the lifetime of the borrowed case, so annotate it to match `text` exactly as you did for `matches`. For building the owned text, `String::push_str` appends a slice, `str::find` locates the next match, and `split_at` cuts a string in two at a byte position.

---

Signature: `pub fn highlight<'t>(&self, text: &'t str) -> Cow<'t, str>`. Add `open: &'a str` and `close: &'a str` fields, and have `new` call `Self::with_markers(needle, "[", "]")`. In `highlight`, if `self.matches(text)` is empty return `Cow::Borrowed(text)`. Otherwise start a `String` and loop with `let mut rest = text; while let Some(at) = rest.find(self.needle) { ... }`: push `&rest[..at]`, the open marker, the needle, the close marker, then set `rest = &rest[at + self.needle.len()..]`. After the loop push what's left of `rest` and return `Cow::Owned`.

<!-- stage: stretch3 -->
Two separate problems are being solved here. Several highlighters need to own the same `Stats` at once, and `highlight` needs to change those stats through a `&self`. Each problem has its own tool, and they're nested one inside the other.

---

`Rc<T>` is shared ownership: `Rc::clone(&rc)` makes another handle to the same value and bumps a count; the value is freed when the last handle goes. `RefCell<T>` is interior mutability: `.borrow_mut()` gives you a mutable guard through a shared reference, with the one-writer rule checked at run time instead of compile time. Not every highlighter has stats, so the field wants to be an `Option`.

---

Add a field `stats: Option<Rc<RefCell<Stats>>>`, set to `None` in `with_markers`. `with_stats` takes `mut self`, assigns `self.stats = Some(Rc::clone(stats));` and returns `self`. In `highlight`, once you know the match count and before either return: `if let Some(stats) = &self.stats { let mut stats = stats.borrow_mut(); stats.searches += 1; stats.matches += count; }`. Keep the guard inside that block so it is released straight away.
