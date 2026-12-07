<!-- stage: core -->
`split` hands out slices of the line, `trim` hands out slices of those, and the struct stores them. No text is copied at any step.

```rust
pub fn parse_departure<'a>(line: &'a str) -> Option<Departure<'a>> {
    let mut fields = line.split('|').map(str::trim);
    let time = fields.next()?;
    let destination = fields.next()?;
    let platform = fields.next()?;
    let calling_points = fields.next()?;
    if fields.next().is_some() || time.is_empty() || destination.is_empty() || platform.is_empty()
    {
        return None;
    }
    Some(Departure {
        time,
        destination,
        platform,
        calling_points,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Timetable<'a> {
    pub station: &'a str,
    pub departures: Vec<Departure<'a>>,
}
```

`?` works on `Option` as it does on `Result`, in a function that returns an `Option`: a `None` leaves the function with `None`. Four calls to `next` take four fields, and a fifth that finds something means the line had too many. Collecting the fields into a `Vec<&str>` and checking its `len()` is just as good; the `Vec` would hold slices, not copies.

`Departure<'a>` says its fields are borrowed from something valid for `'a`. It doesn't say what: at each call to `parse_departure`, `'a` becomes the lifetime of whatever `line` borrows. From then on, the compiler checks every use of that `Departure` against it, wherever the value goes. A `Departure` can't be used after its text is dropped or changed, any more than a bare `&str` could. The parameter is how the struct carries that rule with it.

`Timetable` borrows in two ways: `station` directly, and `departures` through the `Departure`s in its `Vec`. Both come from the same text, so one lifetime covers both. That's why E0106 appeared at `Departure` as well as at `&str`: a type with a lifetime parameter needs one given wherever a struct uses it, because elision only fills in lifetimes in function signatures. The help was right this time because a field's lifetime can only be one the struct declares, or `'static`, which would rule out reading a timetable from a `String`. Declaring one is all the help does.

A `Timetable` with `String` fields would also pass this stage; stretch 2 is where it stops working.

<!-- stage: stretch1 -->
The methods read slices out of `calling_points`, which is itself a slice of the text, so their answers are slices of the text too:

```rust
impl<'a> Departure<'a> {
    pub fn stops(&self) -> Vec<&'a str> {
        let mut stops: Vec<&'a str> = self
            .calling_points
            .split(',')
            .map(str::trim)
            .filter(|stop| !stop.is_empty())
            .collect();
        stops.push(self.destination);
        stops
    }

    pub fn next_stop(&self) -> &'a str {
        self.calling_points
            .split(',')
            .map(str::trim)
            .find(|stop| !stop.is_empty())
            .unwrap_or(self.destination)
    }

    pub fn calls_at(&self, station: &str) -> bool {
        self.stops().contains(&station)
    }
}
```

`impl<'a> Departure<'a>` declares `'a` and then says which `Departure`s the block is for: all of them, whatever their lifetime. Inside, `'a` is a name for the text's lifetime, and that name is what you couldn't have with `impl Departure<'_>`.

There are two lifetimes in every method here. `&self` is a borrow of the `Departure`, which may be short: in the tests, the `Departure` lives inside a block. `'a` is the text's, which is longer. `self.calling_points` has type `&'a str` even when it's read through a short `&self`, because copying a `&'a str` out of a struct gives you the `&'a str`, not something tied to the struct. So the method can promise `&'a str`.

With `-> &str`, rule 3 gives the result `self`'s lifetime. That's a valid signature, and the body satisfies it, since `'a` outlives the borrow of `self`. It's just a weaker promise than the body can keep, and callers are held to the promise: to the compiler, the answer depends on the `Departure` staying alive, hence the E0597. It's `first_unknown` from Phrase book again: rule 3 guesses `self`, and the answer comes from somewhere else. The difference is that here the guess compiles, because a borrow of the `Departure` never outlasts the text, so the mistake only shows at the caller.

A method whose answer really does come from inside the struct, a `&Departure` out of a `Vec` for instance, is where rule 3 is right. Stretch 2 has one.

`calls_at` builds a `Vec` to search it, which is fine for a few stops. Running `split` and `any` over `calling_points`, plus a check of the destination, would avoid it.

<!-- stage: stretch2 -->
`lines()` yields slices of `text`, the first is the station, and the rest go through `parse_departure`:

```rust
pub fn parse_timetable<'a>(text: &'a str) -> Option<Timetable<'a>> {
    let mut lines = text.lines();
    let station = lines.next()?.trim();
    if station.is_empty() {
        return None;
    }
    let departures = lines
        .filter(|line| !line.trim().is_empty())
        .map(parse_departure)
        .collect::<Option<Vec<_>>>()?;
    Some(Timetable {
        station,
        departures,
    })
}

impl<'a> Timetable<'a> {
    pub fn trains_to(&self, station: &str) -> Vec<&Departure<'a>> {
        self.departures
            .iter()
            .filter(|departure| departure.calls_at(station))
            .collect()
    }
}
```

`lines` keeps working on the same iterator after `next()` has taken the first line, so the departures start at the second. Collecting into `Option<Vec<_>>` stops at the first `None`, as collecting into `Result` did in Race results. A `None` doesn't say which line was bad, though; a real parser would return an error type that does, like the one you wrote in Paint mixer.

"Zero-copy" means the text isn't copied; it doesn't mean nothing is allocated. The `Vec` of departures is on the heap, and each `Departure` in it is four pointer-and-length pairs, 64 bytes on a 64-bit machine. What isn't there is a second copy of any station name, however long the timetable is. The pointer test makes that a fact you can check: every field's bytes lie inside the caller's `String`. A version with `String` fields doesn't get past that test: its fields aren't `&str`s for the helper to take, and if they were turned into some, a copy's bytes would sit somewhere else.

The price of not copying is the E0597 from the brief: a `Timetable<'a>` keeps `text` borrowed for as long as it's used, so the text can't be dropped or changed while a timetable from it is in use. If a timetable had to outlive its text, it would have to own its strings, and that's the trade.

`trains_to` has a short borrow and a long one in one type. The `&` points into `self.departures`, a `Vec` the timetable owns, so it's borrowed from the timetable, which is what rule 3 gives it. The `Departure<'a>` it points to still borrows from the text. A test can take a whole `Departure` out of the timetable and keep it after the timetable is gone, but not a reference into its `Vec`.

<!-- stage: stretch3 -->
Trimming gives a slice, so the only names that need new text are the ones with spaces to collapse:

```rust
use std::borrow::Cow;

pub fn tidy_name<'a>(name: &'a str) -> Cow<'a, str> {
    let trimmed = name.trim();
    if !trimmed.contains("  ") {
        return Cow::Borrowed(trimmed);
    }
    let words: Vec<&str> = trimmed.split(' ').filter(|word| !word.is_empty()).collect();
    Cow::Owned(words.join(" "))
}

impl<'a> Timetable<'a> {
    pub fn destinations(&self) -> Vec<Cow<'a, str>> {
        self.departures
            .iter()
            .map(|departure| tidy_name(departure.destination))
            .collect()
    }
}
```

In the standard library, `Cow` is generic over what it borrows:

```rust
pub enum Cow<'a, B: ?Sized + 'a>
where
    B: ToOwned,
{
    Borrowed(&'a B),
    Owned(<B as ToOwned>::Owned),
}
```

`ToOwned` says what the owned version of a borrowed type is: for `str` it's `String`, for `[T]` it's `Vec<T>`. So `Cow<'a, str>` holds either a `&'a str` or a `String`. Either way it derefs to `&str`, which is why the tests can call `len()` on one and pass `&owned` as a `&str`. `into_owned()` gives a `String`: for `Owned` it hands over the one it holds, and only for `Borrowed` does it copy. `to_mut()` is the "clone on write" in the name: it gives a `&mut` to owned text, cloning a borrowed value into an owned one first, which is handy when you only decide to change something part-way through.

The caller pays for a copy only when there was one to make. On a board where most names are tidy, `destinations` allocates the `Vec` and one `String` per untidy name, and nothing else. The `'a` in `Vec<Cow<'a, str>>` is the text's, as in stretch 1, so the names survive the `Timetable` struct.

A `tidy_name` that returned `String` would be simpler and copy every name; one that returned `&str` couldn't return a collapsed name at all, because the text with single spaces doesn't exist anywhere to borrow. `Cow` is for exactly that in-between. The tests' `matches!` checks hold it to that.
