You're building the core of a music app: tracks, playlists, and the ways people want to slice them up. The types are small. The interest is in how they plug into the rest of Rust through traits, so that `{}` formatting, `.parse()`, `.into()` and `for` loops all work on your types.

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

- `Timed::formatted` is a default method. Write it once in the trait, using only `self.seconds()`, as minutes, a colon, and seconds padded to two digits: `3:35`, `3:05`, `0:42`. Minutes just keep counting past an hour: 3660 seconds is `61:00`. Don't write `formatted` again in either `impl`.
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
Tracks arrive from other places: tuples in code, lines in an import file. Teach `Track` the standard conversion traits so callers can use `.into()` and `.parse()`.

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

```rust
let a: Track = ("Low Tide", "The Estuaries", 215).into();
let b: Track = "Low Tide; The Estuaries; 3:35".parse().unwrap();   // a == b
"Low Tide; 3:35".parse::<Track>();          // Err(ParseTrackError::WrongFieldCount)
"Low Tide; The Estuaries; 3:75".parse::<Track>();   // Err(ParseTrackError::BadDuration)

playlist.add(a);                                 // a Track still works
playlist.add(("Kettle On", "Mo Finch", 187));    // and now so does a tuple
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

Copy the first two signatures exactly. `impl Iterator<Item = &Track>` means "some iterator over borrowed tracks, and I'm not saying which type"; the `+ '_` tells the compiler that the iterator borrows from the playlist. That's a lifetime, and they're covered properly at level 5.

- `tracks` yields every track in playing order.
- `longer_than` yields the tracks with strictly more than `seconds` of running time, in order.
- `count_where` returns how many tracks the caller's closure returns `true` for.
- `fits_in` answers "what can I hear before I arrive?": the tracks from the start of the playlist that can be played in order, in full, within the budget. It stops at the first track that would go over, even if a shorter one comes later. A track that lands exactly on the budget fits.
- `numbered` returns one line per track, numbered from 1, using the track's `Display` output: `1. The Estuaries - Low Tide (3:35)`.

```rust
// a playlist of four tracks lasting 215, 187, 241 and 302 seconds
playlist.tracks().map(|t| t.seconds).max();          // Some(302)
playlist.longer_than(240).count();                   // 2
playlist.count_where(|t| t.artist == "Mo Finch");    // 1
playlist.fits_in(450);                               // the first two tracks (215 + 187 = 402)
```

<!-- stage: stretch3 -->
Two people, two playlists, one car. Write an iterator that takes turns: one from the first, one from the second, and so on. Add this struct as written:

```rust
pub struct Alternate<A, B> {
    first: A,
    second: B,
    first_is_next: bool,
}
```

with a constructor and an `Iterator` implementation:

```rust
impl<A, B> Alternate<A, B> {
    pub fn new(first: A, second: B) -> Self
}

impl<A, B> Iterator for Alternate<A, B>
where
    A: Iterator,
    B: Iterator<Item = A::Item>,
```

The bounds say: `A` and `B` can be any two iterator types, as long as they yield the same type of item. That item type is what `Alternate` yields too.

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

You only write `next`. Every other iterator method (`map`, `filter`, `take`, `collect`, `sum`) comes for free.
