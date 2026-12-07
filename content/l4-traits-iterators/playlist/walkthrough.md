<!-- stage: core -->
This stage is Hire shop in one sitting: a trait with one required method and one default method built on it, implemented for two types, plus `Display`. The part worth looking at is the second implementor. A playlist isn't a track, but it lasts a known time, so it is `Timed` too, and `playlist.formatted()` prints `6:42` with no further code. The test's `Advert` makes the same point from outside the crate.

```rust
pub trait Timed {
    fn seconds(&self) -> u32;

    fn formatted(&self) -> String {
        let total = self.seconds();
        format!("{}:{:02}", total / 60, total % 60)
    }
}

impl Track {
    pub fn new(title: &str, artist: &str, seconds: u32) -> Self {
        Track {
            title: title.to_string(),
            artist: artist.to_string(),
            seconds,
        }
    }
}

impl Timed for Track {
    fn seconds(&self) -> u32 {
        self.seconds
    }
}

impl fmt::Display for Track {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - {} ({})", self.artist, self.title, self.formatted())
    }
}

impl Playlist {
    pub fn new(name: &str) -> Self {
        Playlist {
            name: name.to_string(),
            tracks: Vec::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn add(&mut self, track: Track) {
        self.tracks.push(track);
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }
}

impl Timed for Playlist {
    fn seconds(&self) -> u32 {
        self.tracks.iter().map(|t| t.seconds).sum()
    }
}
```

`Track` has a field called `seconds` and a method called `seconds()`. That's fine: `self.seconds` is the field and `self.seconds()` is the method, and Rust never confuses them. In `Playlist::seconds`, `t.seconds` reads the field; `t.seconds()` would call the method and give the same answer.

`Display` calls `formatted` rather than repeating the arithmetic, so the two can't disagree. `Playlist::seconds` is Race results' `map` and `sum`, where Hire shop's `total_quote` had a loop and a running total; the `u32` return type tells `sum` what to add into.

Two mistakes to watch for. `{:02}` belongs on the seconds only: on the minutes it would give `03:35`. And don't write `formatted` in the `impl` blocks. It's legal, an override as `Van`'s `quote` was, but here it would only duplicate the logic, and the `Advert` test shows the default has to work on its own.

The pairing of `len` with `is_empty` is a convention clippy enforces with its `len_without_is_empty` lint: a public type with a public `len` should have `is_empty` as well.

<!-- stage: stretch1 -->
The two conversions have Paint mixer's shapes: `From` for the tuple, which can't fail, and `FromStr`, which can, with its error type named in `type Err`.

```rust
impl From<(&str, &str, u32)> for Track {
    fn from((title, artist, seconds): (&str, &str, u32)) -> Self {
        Track::new(title, artist, seconds)
    }
}

impl FromStr for Track {
    type Err = ParseTrackError;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let fields: Vec<&str> = line.split(';').map(str::trim).collect();
        let [title, artist, duration] = fields[..] else {
            return Err(ParseTrackError::WrongFieldCount);
        };
        let (minutes, seconds) = duration
            .split_once(':')
            .ok_or(ParseTrackError::BadDuration)?;
        let minutes: u32 = minutes.parse().map_err(|_| ParseTrackError::BadDuration)?;
        let seconds: u32 = seconds.parse().map_err(|_| ParseTrackError::BadDuration)?;
        if seconds >= 60 {
            return Err(ParseTrackError::BadDuration);
        }
        Ok(Track::new(title, artist, minutes * 60 + seconds))
    }
}

impl Playlist {
    pub fn add(&mut self, track: impl Into<Track>) {
        self.tracks.push(track.into());
    }

    pub fn import(name: &str, text: &str) -> Result<Playlist, ParseTrackError> {
        let tracks = text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(str::parse)
            .collect::<Result<_, _>>()?;
        Ok(Playlist {
            name: name.to_string(),
            tracks,
        })
    }
}
```

The line `let [title, artist, duration] = fields[..] else { ... }` checks the field count and names the fields in one step: the slice pattern only matches a slice of exactly three items. Checking `fields.len() != 3` and then indexing is equally correct. Parsing `-1` as a `u32` fails, so negative minutes fall out as `BadDuration` without a special case. Paint mixer's other route, `impl From<ParseIntError> for ParseTrackError` giving `BadDuration`, would let a bare `?` convert both number errors. It works, but it's public: it tells every caller that any bad number is a bad duration. `map_err` keeps that decision on the two lines it's about.

`add` is Paint mixer's `mix` with `impl Into` in place of a named type parameter. A plain `Track` still works: the standard library also implements `From<T> for T`, converting every type into itself, and Paint mixer's free `Into` then gives `Track: Into<Track>`.

`import` brings two challenges together: each line goes through your `FromStr`, and the chain collects into a `Result`, as Race results' `parse_times` did, stopping at the first `Err`. `str::parse` is the method used as a function, and the `tracks` field the result ends up in tells it to make `Track`s. The blank lines have to be filtered out before the parse; after it, they're already errors. The `?` still calls `From::from` on the error, and that same `From<T> for T` hands back the `ParseTrackError` unchanged. A `for` loop over `text.lines()` with `?` on each parse and a call to `add` does the same job.

<!-- stage: stretch2 -->
Every method here starts from `self.tracks.iter()`, and most are one adapter and a consumer away from done.

```rust
impl Playlist {
    pub fn tracks(&self) -> impl Iterator<Item = &Track> + '_ {
        self.tracks.iter()
    }

    pub fn longer_than(&self, seconds: u32) -> impl Iterator<Item = &Track> + '_ {
        self.tracks.iter().filter(move |t| t.seconds > seconds)
    }

    pub fn count_where(&self, predicate: impl Fn(&Track) -> bool) -> usize {
        self.tracks.iter().filter(|t| predicate(t)).count()
    }

    pub fn fits_in(&self, budget_seconds: u32) -> Vec<&Track> {
        let mut used = 0;
        self.tracks
            .iter()
            .take_while(|t| {
                used += t.seconds;
                used <= budget_seconds
            })
            .collect()
    }

    pub fn numbered(&self) -> Vec<String> {
        (1..)
            .zip(&self.tracks)
            .map(|(number, track)| format!("{number}. {track}"))
            .collect()
    }
}
```

`tracks` and `longer_than` return the chain unrun, as `finishers` did, which also hides the `Vec`: it could become another collection without breaking a caller. `longer_than` meets Sale day's E0373 without `move`, because the returned iterator holds a closure that reads `seconds`, a parameter that's gone when the function returns.

`count_where` takes a closure, as Sale day's functions did, and wraps it for `filter`, which hands its own closure a `&&Track`. That's the wrapper from Race results' `confirmed_bibs`.

`fits_in` is the new one. Its closure captures `used` and changes it, so it's `FnMut`, like the counter in `three_for_two`, and `take_while` accepts that. `take_while` stops at the first `false` and never pulls another track, which is the "stops at the first track that doesn't fit" rule. A `filter` that added only the tracks it kept would skip the long track and carry on to the jingle, which is the bug `fits_in_stops_at_the_first_track_that_does_not_fit` catches. A `filter` that added every track would pass, since the total never goes back down, but it would keep pulling to the end of the list.

`numbered` zips an endless range with the tracks. `zip` ends when either side ends, so `1..` is as harmless here as it was in `free_bibs`. `&self.tracks` works as `zip`'s argument because `zip` takes anything a `for` loop could go through, and a `&Vec` goes through as `iter()`. `enumerate()`, which pairs each item with its index from 0, with `n + 1` on the index, works equally well.

<!-- stage: stretch3 -->
`Alternate` is a struct that remembers where it has got to, and `next` moves it on by one item. Every adapter you've used is built the same way: `Filter` and `Take` are structs that wrap another iterator.

```rust
pub struct Alternate<A, B> {
    first: A,
    second: B,
    first_is_next: bool,
}

impl<A, B> Alternate<A, B> {
    pub fn new(first: A, second: B) -> Self {
        Alternate {
            first,
            second,
            first_is_next: true,
        }
    }
}

impl<A, B> Iterator for Alternate<A, B>
where
    A: Iterator,
    B: Iterator<Item = A::Item>,
{
    type Item = A::Item;

    fn next(&mut self) -> Option<Self::Item> {
        let from_first = self.first_is_next;
        self.first_is_next = !from_first;
        if from_first {
            self.first.next().or_else(|| self.second.next())
        } else {
            self.second.next().or_else(|| self.first.next())
        }
    }
}
```

Why is `Item` an associated type and not a parameter, `Iterator<T>`? With a parameter, one type could implement `Iterator<u32>` and `Iterator<String>` both, and a call to `next()` or `sum()`, or a `for` loop, could need telling which one you meant. With an associated type there is one `impl Iterator` per type, and that impl decides `Item`, so the item type follows from the iterator type. That's why `A::Item` names exactly one type, and why `B: Iterator<Item = A::Item>` can require the two to match. Drop that bound and `next` fails with E0308, "expected `Option<<A as Iterator>::Item>`, found `Option<<B as Iterator>::Item>`".

The traits you've met split the same way. Trait parameters are inputs, and a type can have an impl for each: `TryFrom<u32>`'s source, `Mul<u32>`'s right-hand side. Associated types are what each impl decides: one `Error` per `TryFrom` impl, one `Output` per `Mul` impl, one `Err` for a type's `FromStr`.

The bounds sit on the `Iterator` impl, not the struct, as `Case`'s did in Museum labels: only `next` needs them.

`or_else` takes a closure, so the fallback's `next()` only runs when the first side gave `None`. `.or(self.second.next())` would pull from the second side on every call and throw the item away whenever the first had one. Flipping the flag even after one side is exhausted keeps it simple: from then on, every call reaches the other side directly or through the fallback.

Nothing in `new` touches the iterators, and `next` pulls one item per call, so endless ranges work. And once `next` exists, `map`, `filter` and `sum` come free as `Iterator`'s default methods, as `formatted` did on `Timed`.
