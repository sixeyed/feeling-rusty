<!-- stage: core -->
A trait is a promise about behaviour. `Timed` promises one thing, `seconds()`, and that is enough to build more on top: `formatted` is written once, inside the trait, in terms of the promise. Any type that implements `seconds` gets `formatted` without writing it. The test with the `Advert` struct proves the point, since the library has never seen that type.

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

`Track` has a field called `seconds` and a method called `seconds()`. That's fine: `self.seconds` is the field and `self.seconds()` is the method, and Rust never confuses them.

`Display` is the trait behind `{}`. You implement one method, `fmt`, and in return you get `println!("{track}")`, `format!` and `.to_string()`, because the standard library implements `ToString` for everything that is `Display`. Inside `fmt`, `write!` sends text straight to the formatter. Writing `format!(...)` there and then writing that string to `f` works, but builds a temporary `String` for nothing.

`Playlist` implementing the same trait is where it pays off. A playlist's length is the sum of its tracks' lengths, and `playlist.formatted()` prints `6:42` with no further code.

Two mistakes to watch for. `{:02}` belongs on the seconds only: on the minutes it would give `03:35`. And don't implement `formatted` in the `impl` blocks. It's legal (that's called overriding a default), but here it would only duplicate the logic.

The pairing of `len` with `is_empty` is a convention clippy enforces: if a type has one it should have the other.

<!-- stage: stretch1 -->
`From` and `FromStr` are the standard ways to say "a `Track` can be made from one of those". Implementing them, instead of inventing `Track::from_tuple` and `Track::parse_line`, means your type works with machinery that already exists: `.into()`, `.parse()`, and any generic code written against those traits.

```rust
impl From<(&str, &str, u32)> for Track {
    fn from((title, artist, seconds): (&str, &str, u32)) -> Self {
        Track::new(title, artist, seconds)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseTrackError {
    WrongFieldCount,
    BadDuration,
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
}
```

You implement `From` and get `Into` for free: the standard library has a blanket rule that if `Track: From<T>` then `T: Into<Track>`. Always implement `From`, never `Into` directly. The `from` function destructures the tuple right in its parameter list, which is allowed because a parameter is a pattern.

`FromStr` differs from `From` in one important way: it can fail, so it has an associated type, `Err`, that says what failure looks like. `"...".parse::<Track>()` is a thin wrapper that calls your `from_str`.

The line `let [title, artist, duration] = fields[..] else { ... }` checks the field count and names the fields in one step: the slice pattern only matches a slice of exactly three items. Checking `fields.len() != 3` and then indexing is equally correct. Parsing `-1` as a `u32` fails, so negative minutes fall out as `BadDuration` without a special case.

`impl Into<Track>` in argument position makes `add` generic: it accepts any type that can convert, and the conversion happens inside. Existing calls that pass a `Track` keep working, because every type is `Into` itself. This is a common way to make an API pleasant to call, but use it with restraint. If every parameter is `impl Into<...>`, signatures stop telling you anything.

A common slip is `type Err = String`. It works, but callers can then only compare messages.

<!-- stage: stretch2 -->
Each of these methods is a pipeline: a source (`self.tracks.iter()`), zero or more adapters that transform the stream, and sometimes a consumer that produces a final value. Adapters are lazy. Nothing runs until something pulls items through.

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

Why return `impl Iterator` from `tracks` and not `&Vec<Track>`? Because it hides the storage. Callers can chain whatever they like onto it, and you can change the `Vec` to something else later without breaking them. It also avoids naming the real return type of `longer_than`, which is a `Filter` wrapped around a slice iterator and a closure type that can't be written down at all.

`longer_than` needs `move`. The returned iterator contains the closure, and the closure uses `seconds`, a local variable that disappears when the function returns. `move` makes the closure take its own copy. Leave it out and the compiler tells you the closure may outlive the function.

`count_where` goes the other way: the caller supplies the closure. `impl Fn(&Track) -> bool` accepts any closure or function with that shape. `filter` passes its closure a `&&Track`, so `filter(predicate)` on its own doesn't type-check. The small wrapper `|t| predicate(t)` lets auto-deref smooth that over.

`fits_in` shows a closure with memory. It captures `used` mutably and updates it on each call, which makes it an `FnMut` closure. `take_while` stops at the first `false` and never looks further, which is exactly the "stops at the first track that doesn't fit" rule. `filter` here would be a bug: it would skip the long track and carry on to the jingle.

`numbered` zips an endless range with the tracks. `zip` ends when the shorter side ends, so the infinite `1..` is harmless. `enumerate()` and `n + 1` works equally well.

<!-- stage: stretch3 -->
Every adapter you used in the last stage is a struct that implements `Iterator` by wrapping another iterator. `Alternate` is the same idea with two iterators inside. The trait asks for very little: say what you yield, and write `next`.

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

The struct is generic over two types, and the `where` clause is where the trait bounds go. `A: Iterator` says the first thing can be iterated. `B: Iterator<Item = A::Item>` says the second can too, and that it yields the same type. `Item` is an associated type: each iterator type has exactly one. Without that second bound, nothing would stop someone alternating numbers with strings, and `next` would have no single type to return.

Notice the bounds are on the `Iterator` impl and not on the struct or on `new`. That's the usual style: constrain the code that needs the constraint.

`next` takes `&mut self` because producing an item changes the iterator's state: here the flag, and the inner iterators' own positions. The body reads as "flip the turn, ask whoever's turn it was, fall back to the other". `or_else` takes a closure so the fallback's `next()` is only called when it's needed. Plain `.or(self.second.next())` would pull an item from the second iterator every single time and throw it away whenever the first had one: items would silently vanish.

Flipping the flag even after one side is exhausted keeps the logic simple. Once `first` is empty, every call either asks `second` directly or falls through to it.

The laziness test, with two endless ranges and `take(5)`, passes without any effort. Nothing in `new` touches the iterators, and `next` pulls one item per call. It would fail if you'd collected both sides into `Vec`s up front, which is the tempting shortcut: simpler to write, but it does all the work before the first item is asked for, and never finishes on an endless input.

And once `next` exists, `map`, `filter`, `sum`, `collect` and around seventy other methods work on `Alternate`. They are default methods on the `Iterator` trait, the same mechanism as `formatted` on `Timed` in the first stage.
