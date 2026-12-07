Ashcombe Central's departure board is fed from one block of text: the station's name on the first line, then a line for every train. Screens all over the station read that text many times a minute, so the library that parses it copies nothing. Every record it hands out is made of slices of the text itself, and a station name is only copied when it has to be tidied first.

<!-- stage: core -->
In Phrase book, functions returned `&str`s borrowed from their inputs, and a signature said which input. In Trail profile you handed out windows onto the caller's data without copying it. This time the borrowed slices are kept: stored in a struct, as its fields.

A departure is one line of four fields, separated by `|`, with spaces around them:

```text
07:15 | Millbrook Parkway | 2 | Ashby Road, Coldwater
```

The time, the destination, the platform, and the stations the train calls at on the way, separated by commas. The starter has the struct for it:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Departure<'a> {
    pub time: &'a str,
    pub destination: &'a str,
    pub platform: &'a str,
    pub calling_points: &'a str,
}
```

A struct that holds a reference needs a lifetime parameter, declared after its name as `<'a>` and used on each borrowed field, as a generic struct declares `<T>` and uses `T`. Read it as "a `Departure<'a>` holds four `&str`s that are valid for `'a`". It's a promise the compiler checks wherever a `Departure` is made or used: no `Departure` may be used after the text its fields borrow from is gone. The struct owns none of its text, so making one copies nothing: each field is a pointer and a length.

Write the function the starter stubs:

```rust
pub fn parse_departure<'a>(line: &'a str) -> Option<Departure<'a>>
```

- A line has exactly four fields separated by `|`. Fewer or more gives `None`.
- Each field has the spaces around it trimmed.
- The time, the destination and the platform can't be empty. The calling points can: a train that runs non-stop has nothing after the last `|`.

The signature is Phrase book's with a struct in it: the `Departure` that comes back borrows from `line`.

```rust
parse_departure("07:15 | Millbrook Parkway | 2 | Ashby Road, Coldwater")
// Some(Departure { time: "07:15", destination: "Millbrook Parkway", platform: "2", calling_points: "Ashby Road, Coldwater" })
parse_departure("08:05 | Kirkby Fell | 1 |")       // calling_points is ""
parse_departure("07:15 | Millbrook Parkway | 2")   // None: three fields
parse_departure("07:15 |  | 2 | Ashby Road")       // None: no destination
```

Then declare the struct for a whole timetable yourself, below `Departure`. Stretch 2 fills it in. It has two public fields: `station`, the station's name, borrowed from the text, and `departures`, a `Vec` of the `Departure`s read from it. Give it this derive line:

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Timetable
```

The lifetimes are yours to write, and this stage checks that `src/lib.rs` declares `Timetable` with a lifetime parameter. Written with none, it fails with two **E0106** "missing lifetime specifier" errors, labelled "expected named lifetime parameter": one at the `&str`, and one at `Departure`, because `Departure` has a lifetime parameter too and a struct field must say what it is. Each comes with "help: consider introducing a named lifetime parameter" and shows the fix for its own field. In Phrase book that help was often a trap; this time take it, for both fields. Elision doesn't fill in a struct's field types: every borrowed field names its lifetime. Declare `<'a>` and use it on neither field and you get **E0392** "lifetime parameter `'a` is never used"; use `'a` without declaring it and you get **E0261** "use of undeclared lifetime name `'a`".

<!-- stage: stretch1 -->
Methods on a struct with a lifetime parameter go in an `impl` block that declares the parameter, then uses it, just as `impl<T> Fleet<T>` did in Hire shop:

```rust
impl<'a> Departure<'a> {
    // inside, 'a is the lifetime of the text the departure borrows from
}
```

Add three methods:

```rust
impl<'a> Departure<'a> {
    pub fn stops(&self) -> Vec<&'a str>
    pub fn next_stop(&self) -> &'a str
    pub fn calls_at(&self, station: &str) -> bool
}
```

- `stops` lists every station the train stops at, in order: each calling point with the spaces around it trimmed, then the destination. A non-stop train's only stop is its destination.
- `next_stop` is the first station the train stops at: its first calling point, or its destination if it has none.
- `calls_at` says whether the train stops at `station`, on the way or at the end. It compares whole names: "Ashby" isn't "Ashby Road".

```rust
let departure = parse_departure("07:42 | Château-Lérin | 4 | Saltmarsh, Bérigny").unwrap();
departure.stops()                // ["Saltmarsh", "Bérigny", "Château-Lérin"]
departure.next_stop()            // "Saltmarsh"
departure.calls_at("Bérigny")    // true
```

Look at the return types. `&'a str` says the answer is borrowed from the timetable's text, the same text the departure borrows from, not from the `Departure`. A caller can keep the answer after the `Departure` is dropped, and two tests do. Write `-> &str` instead and elision's rule 3 ties the answer to `&self`. The library still compiles, but the tests don't: **E0597** "`departure` does not live long enough", with the label "`departure` dropped here while still borrowed". On the `stops` test, the error adds a note that "`stops` is a collection that stores borrowed references" and the help "buffer reuse with borrowed references requires unsafe code or restructuring". Ignore the help. Nothing needs restructuring except the signature.

The `impl` line has two errors worth knowing:

- **E0726** "implicit elided lifetime not allowed here", if you write `impl Departure {`. Its help, "indicate the anonymous lifetime", suggests `impl Departure<'_>`. `'_` is a lifetime with no name, and it compiles, but it leaves you nothing to write in a return type: you need `'a` by name.
- **E0261** "use of undeclared lifetime name `'a`", if you write `impl Departure<'a>` without `impl<'a>`. One help puts `<'a>` on the method instead. That declares a new lifetime with nothing to do with the struct's, and the body fails with "lifetime may not live long enough": "method was supposed to return data with lifetime `'a` but it is returning data with lifetime `'1`". Take the other help: `impl<'a>`.

<!-- stage: stretch2 -->
Now the whole board, using the `Timetable` you declared in core:

```text
Ashcombe Central
07:15 | Millbrook Parkway | 2 | Ashby Road, Coldwater
07:42 | Château-Lérin | 4 | Saltmarsh, Bérigny, Upper Wendle
08:05 | Kirkby Fell | 1 |
```

```rust
pub fn parse_timetable<'a>(text: &'a str) -> Option<Timetable<'a>>

impl<'a> Timetable<'a> {
    pub fn trains_to(&self, station: &str) -> Vec<&Departure<'a>>
}
```

- The first line is the station's name, with the spaces around it trimmed. Every line after it is a departure, read as `parse_departure` reads one. A blank line, or one with only spaces, is skipped.
- If the station's name is missing (the text is empty, or its first line is blank) or any other line isn't a departure, the result is `None`. A station with no trains is fine.
- `trains_to` lists the departures that stop at `station`, in timetable order.

```rust
let timetable = parse_timetable(text).unwrap();
timetable.station                    // "Ashcombe Central"
timetable.departures.len()           // 3
timetable.trains_to("Bérigny")       // [the 07:42]
```

Nothing is copied. The `Vec` of departures is new, but every `&str` in the timetable is a slice of `text`, and a test checks it. Its helper, `lies_inside(part, text)`, takes `as_ptr()`, the address of a `&str`'s first byte (Moving day used it on `String`s), turns the two addresses into numbers with `as usize`, and checks that `part` starts at or after the start of `text` and ends (its start plus its length) at or before the end of `text`; a copy with the same letters is somewhere else in memory and fails. No `unsafe` is needed to look at an address, only to use one.

`trains_to` returns two lifetimes in one type. The `&` is borrowed from the timetable, because the departures live in its `Vec`, and rule 3 gives it `self`'s lifetime. The `'a` inside is the text's, as always. Writing `&'a Departure<'a>` claims the departures live as long as the text, which isn't true, and fails with "lifetime may not live long enough".

The borrow goes one way: the text must outlive the timetable. A caller who reads a timetable from a `String` that's dropped first gets **E0597** "`text` does not live long enough", with "`text` dropped here while still borrowed". The departures can outlive the `Timetable` struct, though, as long as the text is there: one test takes a departure out of a timetable and keeps it after the timetable is gone.

Leave the lifetimes out of `parse_timetable`'s signature and it still compiles, by rule 2, with a warning: "hiding a lifetime that's elided elsewhere is confusing". Write them as shown.

<!-- stage: stretch3 -->
Some of the board's text has been typed by hand, with stray spaces: `Kirkby  Fell`. The screens want tidy names, but most names are tidy already, and copying all of them to fix a few would undo the work of the last stage. What you want is a value that's sometimes borrowed and sometimes owned. The standard library has one, `std::borrow::Cow` ("clone on write"). For text, it's an enum of two variants:

```rust
Cow::Borrowed(&'a str)   // the text as it was, borrowed
Cow::Owned(String)       // new text, owned
```

and its type is `Cow<'a, str>`. Add `use std::borrow::Cow;` at the top of `src/lib.rs`; without it you get **E0425** "cannot find type `Cow` in this scope" where it's a type, and **E0433** with the same words where you write `Cow::Borrowed`. Write:

```rust
pub fn tidy_name<'a>(name: &'a str) -> Cow<'a, str>

impl<'a> Timetable<'a> {
    pub fn destinations(&self) -> Vec<Cow<'a, str>>
}
```

- `tidy_name` trims the whitespace at either end of `name`, and turns every run of two or more spaces inside it into one space.
- Only a name with spaces to collapse is copied, into `Cow::Owned`. Anything else is `Cow::Borrowed`, and that includes a name that only needed trimming: a trimmed `&str` is a slice of the original.
- `destinations` is every departure's destination, tidied, in timetable order. Like `stops`, it can be kept after the `Timetable` struct is gone.

```rust
tidy_name("Château-Lérin")      // Cow::Borrowed("Château-Lérin"), the very same bytes
tidy_name("  Upper Wendle ")    // Cow::Borrowed("Upper Wendle"), a slice of the original
tidy_name("Kirkby  Fell")       // Cow::Owned(String::from("Kirkby Fell"))
```

A `Cow<str>` can be used as a `&str`: `str` methods work on it, and `&name` can be passed where a `&str` is wanted. `into_owned()` turns it into a `String`, copying the text only if it was borrowed. Returning a bare `&str` or `String` where a `Cow` is wanted fails with **E0308** "mismatched types": "expected `Cow<'_, str>`, found `&str`" (or "found `String`").

The tests check which variant they got with `matches!`. `matches!(value, pattern)` is `true` if the value fits the pattern, a one-arm `match`: `matches!(tidied, Cow::Borrowed(_))` is true for a borrowed `Cow`, whatever it holds. A `tidy_name` that always copies fails those tests, and so does one that never does.

This stage checks that `src/lib.rs` uses `Cow`.
