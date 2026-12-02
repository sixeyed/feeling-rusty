A colleague who is new to Rust has written a small text-statistics library called char census. It compiles, and it gave the right answers for everything they tried, which was all plain English. Then the bug reports came in: "naïve café" has the wrong length, Zoë has lost a letter, and some inputs crash the program. Your job is to fix the code so it does what its doc comments say. The tests are right; the code is wrong.

<!-- stage: core -->
`src/lib.rs` has four functions, and each one has a bug. The doc comment above each function describes the correct behaviour:

```rust
pub fn char_count(text: &str) -> usize     // number of characters
pub fn letter_count(text: &str) -> usize   // number of letters, in any alphabet
pub fn word_count(text: &str) -> usize     // number of whitespace-separated words
pub fn widest_line(text: &str) -> usize    // width in characters of the widest line
```

Run the tests and read the failures: each one shows the value the code produced (`left`), the value expected (`right`), and usually the input that caused it. Fix the functions without changing their signatures. A test or two already passes; those are there to make sure a fix doesn't break the plain-English cases.

```rust
char_count("naïve café")          // 10
letter_count("Zoë")               // 3
word_count("one  two\tthree")     // 3
word_count("")                    // 0
widest_line("one\nthree")         // 5
```

The background you need: a Rust `&str` is stored as UTF-8 bytes, and one character can take from one to four bytes. `a` is one byte, `ï` is two and `🦀` is four. A `char` is one whole character, however many bytes it takes to store.

<!-- stage: stretch1 -->
The same colleague wrote a module of helpers for names and capitals in `src/stretch1.rs`. It isn't part of the library yet. Add this line to `src/lib.rs`, near the top:

```rust
pub mod stretch1;
```

Now the stage's tests compile, and fail. Fix the three functions in `src/stretch1.rs`:

```rust
pub fn capitalise(word: &str) -> String   // first character upper case, the rest untouched
pub fn initials(name: &str) -> String     // first character of each word, upper case
pub fn is_shouting(text: &str) -> bool    // has a letter, and every letter is upper case
```

```rust
capitalise("élan")           // "Élan"
capitalise("")               // ""
initials("Zoë Åkesson")      // "ZÅ"
initials("  alan turing ")   // "AT"
is_shouting("WATCH OUT!")    // true
is_shouting("123")           // false, there are no letters
```

Some of these bugs are panics rather than wrong answers. A panic message tells you the file and line it came from, and often says exactly what went wrong.

<!-- stage: stretch2 -->
Next is a letter-frequency table in `src/stretch2.rs`. Add `pub mod stretch2;` to `src/lib.rs` and fix the three functions:

```rust
pub fn letter_frequencies(text: &str) -> [u32; 26]
```

Counts the letters `a` to `z`, ignoring case: entry 0 is the count for `a`, entry 25 for `z`. Everything else is skipped, including accented letters (`é` is not counted as an `e`).

```rust
pub fn most_common_letter(text: &str) -> char
```

The most common of those letters, in lower case. Ties go to the letter that comes first in the alphabet. If there are no `a` to `z` letters at all the result is `'?'`.

```rust
pub fn letter_percentage(text: &str) -> u32
```

The percentage of the characters in `text` that are letters of any alphabet, rounded down. Empty text gives 0. It uses your fixed `letter_count` from the core stage.

```rust
letter_frequencies("AbBa")[0]    // 2  (the count for 'a')
most_common_letter("abba")       // 'a'
most_common_letter("1 + 1")      // '?'
letter_percentage("ab12")        // 50
letter_percentage("é1")          // 50
```

This stage is about turning characters into numbers and back with `as`, and about integer arithmetic. Both do exactly what you tell them, even when that isn't what you meant.

<!-- stage: stretch3 -->
The last module, `src/stretch3.rs`, builds new text. Add `pub mod stretch3;` to `src/lib.rs` and fix the three functions:

```rust
pub fn truncate(text: &str, max: usize) -> String
```

Shortens text to at most `max` characters. Text that fits is returned unchanged. Text that has to be cut ends with an ellipsis, `…`, which counts as one of the `max` characters. You can assume `max` is at least 1.

```rust
pub fn pad_right(text: &str, width: usize) -> String
```

Adds spaces on the right until the text is `width` characters wide. Text that is already that wide or wider is returned unchanged.

```rust
pub fn rot13(text: &str) -> String
```

The ROT13 cipher: each letter `a` to `z` or `A` to `Z` moves 13 places along the alphabet, wrapping round from `z` to `a` and keeping its case. Everything else, including accented letters, stays as it is.

```rust
truncate("hello world", 6)    // "hello…"
truncate("hello", 5)          // "hello"
truncate("naïve café", 3)     // "na…"
pad_right("café", 6)          // "café  "
pad_right("lengthy", 3)       // "lengthy"
rot13("xyz")                  // "klm"
rot13("café 🦀")               // "pnsé 🦀"
```

Expect more than one bug per function this time. Fix one failing assertion, run the tests again, and see what the next one tells you.
