You're building the core of a music app: tracks, playlists, and the ways people want to slice them up. The types are small. The interest is in how they plug into the rest of Rust through traits, so that `{}` formatting, `.parse()`, `.into()` and `for` loops all work on your types. This is the last challenge of Level 4: the first three stages use what the six before it taught, together, and the last has you write an iterator of your own.

<!-- stage: core -->
The starter has a `Timed` trait, a `Track` struct, a `Playlist` struct and the shells of their methods. Fill them in.

```rust
pub trait Timed {
    fn seconds(&self) -> u32;
    fn formatted(&self) -> String { ... }   // default method
}

impl Track {
    pub fn new(title: &str, artist: &str, seconds: u32) -> Self
}
impl Timed for Track
impl fmt::Display for Track

impl Playlist {
    pub fn new(name: &str) -> Self
    pub fn name(&self) -> &str
    pub fn add(&mut self, track: Track)
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
}
impl Timed for Playlist
```

- `formatted` is a default method, like `quote` in Hire shop: write it once in the trait, using only `self.seconds()`, and not again in either `impl`. The tests implement `Timed` for a type of their own that only gives `seconds`. The format is minutes, a colon, and seconds padded to two digits: `3:35`, `3:05`, `0:42`. Minutes just keep counting past an hour: 3660 seconds is `61:00`.
- A track's `seconds()` is its own length. A playlist's is the total of its tracks.
- A track displays as `Artist - Title (m:ss)`.

```rust
let track = Track::new("Low Tide", "The Estuaries", 215);
track.formatted();            // "3:35"
track.to_string();            // "The Estuaries - Low Tide (3:35)"

let mut playlist = Playlist::new("Road trip");
playlist.add(track);
playlist.add(Track::new("Kettle On", "Mo Finch", 187));
playlist.formatted();         // "6:42"
```

<!-- stage: stretch1 -->
Tracks arrive from other places: tuples in code, lines in an import file. Give `Track` the conversions from Paint mixer, so callers can use `.into()` and `.parse()`.

Implement `From<(&str, &str, u32)> for Track`, where the tuple is `(title, artist, seconds)`.

Add this error type as written, and implement `std::str::FromStr for Track` with `type Err = ParseTrackError`:

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum ParseTrackError {
    WrongFieldCount,
    BadDuration,
}
```

The text format is `Title; Artist; m:ss`:

- exactly three fields separated by `;`, each with surrounding spaces trimmed. Any other number of fields is `WrongFieldCount`.
- the duration is minutes, a colon, seconds. Both parts must parse as `u32` and the seconds must be less than 60. Anything else is `BadDuration`.

Then loosen `Playlist::add` so it takes anything that can become a track:

```rust
pub fn add(&mut self, track: impl Into<Track>)
```

Last, read a whole import file into a playlist:

```rust
pub fn import(name: &str, text: &str) -> Result<Playlist, ParseTrackError>
```

- `text` has one track per line, in the format above. Lines that are empty, or only spaces, are skipped.
- The first line that doesn't parse stops the import, and its error is the result.

```rust
let a: Track = ("Low Tide", "The Estuaries", 215).into();
let b: Track = "Low Tide; The Estuaries; 3:35".parse().unwrap();   // a == b
"Low Tide; 3:35".parse::<Track>();          // Err(ParseTrackError::WrongFieldCount)
"Low Tide; The Estuaries; 3:75".parse::<Track>();   // Err(ParseTrackError::BadDuration)

playlist.add(a);                                 // a Track still works
playlist.add(("Kettle On", "Mo Finch", 187));    // and now so does a tuple

Playlist::import("Road trip", "Low Tide; The Estuaries; 3:35\n\nKettle On; Mo Finch; 3:07\n")
// Ok: a playlist called "Road trip" with two tracks
Playlist::import("Broken", "Low Tide; 3:35\nKettle On; Mo Finch; 3:75")
// Err(ParseTrackError::WrongFieldCount): the first bad line
```

<!-- stage: stretch2 -->
Give `Playlist` some ways to ask questions about its tracks. Each one is a short iterator chain; none of them needs a `for` loop or an index.

```rust
impl Playlist {
    pub fn tracks(&self) -> impl Iterator<Item = &Track> + '_
    pub fn longer_than(&self, seconds: u32) -> impl Iterator<Item = &Track> + '_
    pub fn count_where(&self, predicate: impl Fn(&Track) -> bool) -> usize
    pub fn fits_in(&self, budget_seconds: u32) -> Vec<&Track>
    pub fn numbered(&self) -> Vec<String>
}
```

The first two return the iterator itself, as `finishers` did in Race results. Copy their signatures exactly. The `+ '_` says that the iterator borrows from the playlist; it's a lifetime, and those are explained at Level 5. Write it as given.

- `tracks` yields every track in playing order.
- `longer_than` yields the tracks with strictly more than `seconds` of running time, in order.
- `count_where` returns how many tracks the caller's closure returns `true` for.
- `fits_in` answers "what can I hear before I arrive?": the tracks from the start of the playlist that can be played in order, in full, within the budget. It stops at the first track that would go over, even if a shorter one comes later. A track that lands exactly on the budget fits.
- `numbered` returns one line per track, numbered from 1, using the track's `Display` output: `1. The Estuaries - Low Tide (3:35)`.

Two adapters you haven't used yet fit the last two: `take_while(|x| ...)` yields items until its closure first says `false`, then stops for good, and `a.zip(b)` pairs the items of two iterators, `(a1, b1)`, `(a2, b2)` and so on, until either runs out.

```rust
// a playlist of four tracks lasting 215, 187, 241 and 302 seconds
playlist.tracks().map(|t| t.seconds).max();          // Some(302)
playlist.longer_than(240).count();                   // 2
playlist.count_where(|t| t.artist == "Mo Finch");    // 1
playlist.fits_in(450);                               // the first two tracks (215 + 187 = 402)
```

<!-- stage: stretch3 -->
Two people, two playlists, one car. Write an iterator that takes turns: one from the first, one from the second, and so on.

Every iterator you've used so far came from the standard library. Here is the trait they all implement, cut down to the part you write:

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // and around seventy default methods: map, filter, take, sum, collect...
}
```

`type Item;` is an associated type, the same kind of item as `type Err` in `FromStr` and `type Output` in `Add`, seen from the trait's side: a name the trait leaves for each impl to fill in. `next` hands out the next item, or `None` when there are no more. An iterator is a struct that remembers where it has got to, and implementing `Iterator` for it means writing `type Item = ...;` and `next`.

Add this struct as written:

```rust
pub struct Alternate<A, B> {
    first: A,
    second: B,
    first_is_next: bool,
}
```

with a constructor and an `Iterator` implementation with this header:

```rust
impl<A, B> Alternate<A, B> {
    pub fn new(first: A, second: B) -> Self
}

impl<A, B> Iterator for Alternate<A, B>
where
    A: Iterator,
    B: Iterator<Item = A::Item>,
{
    // type Item, and next
}
```

`A::Item` is the item type of `A`, and it can only be written because `A: Iterator` is stated first: until `A` is known to be an iterator, the compiler doesn't know it has an `Item`. The bounds say `A` and `B` can be any two iterator types, as long as they yield the same type of item, and that type is what `Alternate` yields too: say so with `type Item`. Leave it out and you get E0046, "not all trait items implemented, missing: `Item`", as a missing method gave in Hire shop.

- The first item comes from `first`, the next from `second`, and so on in turn.
- When one side runs out, the rest of the other side follows with no gaps.
- When both are finished, `next` returns `None`.
- Nothing is pulled from either iterator until someone asks for it, so it must work with iterators that never end.

Because it's generic, it works on anything, not only tracks:

```rust
let mixed: Vec<char> = Alternate::new("ab".chars(), "WXYZ".chars()).collect();
// ['a', 'W', 'b', 'X', 'Y', 'Z']

let shared = Alternate::new(yours.tracks(), mine.tracks());   // an Iterator<Item = &Track>
```

Once `next` exists, every default method of `Iterator` (`map`, `filter`, `take`, `collect`, `sum`) works on `Alternate`, and the tests use several.
