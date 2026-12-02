<!-- stage: core -->
Three of the four bugs come from one misunderstanding. In many languages a string is a sequence of characters and its length is the number of characters. A Rust `&str` is a sequence of UTF-8 *bytes*, and `len()` is the number of bytes, because that is the number Rust can give you instantly. Plain ASCII characters are one byte each, so the two counts agree until somebody types an accent. "naïve café" is 10 characters and 12 bytes: `ï` and `é` take two bytes each.

`char_count` needs `chars().count()`, which decodes the bytes and counts whole characters. `letter_count` was looping over bytes and comparing against `a..z` and `A..Z`; the two bytes that make up `ë` are both outside those ranges, so Zoë came out as two letters. Looping over `chars()` and asking `is_alphabetic()` works for every alphabet.

`word_count` is an edge-case bug rather than a Unicode one. `split(' ')` cuts at every single space, so `"a  b"` splits into `"a"`, `""`, `"b"`, and empty text splits into one empty piece. `split_whitespace` handles runs of any whitespace and never produces an empty word.

`widest_line` already used `chars()`, and its bug is the classic one in "do something at each separator" loops: the last line has no separator after it, so it was never compared. Letting `lines()` do the splitting removes the problem.

```rust
pub fn char_count(text: &str) -> usize {
    text.chars().count()
}

pub fn letter_count(text: &str) -> usize {
    let mut count = 0;
    for c in text.chars() {
        if c.is_alphabetic() {
            count += 1;
        }
    }
    count
}

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn widest_line(text: &str) -> usize {
    let mut widest = 0;
    for line in text.lines() {
        widest = widest.max(line.chars().count());
    }
    widest
}
```

Keeping the original `widest_line` loop and adding one more comparison after it is a perfectly good fix as well. The mistake to avoid is fixing it with `line.len()`, which passes the last-line test and brings the byte bug back; the `żółć` test is there to catch that.

One caveat for later: a `char` is a Unicode scalar value, which is not always what a reader sees as one character. Some emoji and some accented letters are built from several `char`s. Handling those properly needs a crate, and it's out of scope here.

<!-- stage: stretch1 -->
The panics here are Rust refusing to hand you half a character. `&word[..1]` means "the first byte", and for `"élan"` the first byte is half of `é`. A `&str` must always be valid UTF-8, so instead of producing garbage the slice panics: "byte index 1 is not a char boundary; it is inside 'é' (bytes 0..2)". The same line panics on an empty word because there is no byte 1 to slice up to.

`initials` shows what happens when you get round that check. `word.as_bytes()[0]` takes the first byte, and `as char` turns that single byte into a character of its own. For `Å`, stored as the bytes `0xC3 0x85`, you get `Ã`. No panic, just a wrong answer, which is worse. It also split on single spaces, so a double space produced an empty word and indexing byte 0 of nothing panicked.

The fix in both cases is to stop thinking in positions and take characters from `chars()`. Upper-casing has a wrinkle: `to_ascii_uppercase` only changes `a` to `z`, so `é` needs `to_uppercase`, and that returns a sequence of chars rather than one, because some letters grow when upper-cased (`ß` becomes `SS`). `String::extend` adds the whole sequence.

```rust
pub fn capitalise(word: &str) -> String {
    let mut result = String::with_capacity(word.len());
    for (position, c) in word.chars().enumerate() {
        if position == 0 {
            result.extend(c.to_uppercase());
        } else {
            result.push(c);
        }
    }
    result
}

pub fn initials(name: &str) -> String {
    let mut result = String::new();
    for word in name.split_whitespace() {
        if let Some(first) = word.chars().next() {
            result.extend(first.to_uppercase());
        }
    }
    result
}

pub fn is_shouting(text: &str) -> bool {
    let mut seen_letter = false;
    for c in text.chars() {
        if c.is_alphabetic() {
            if !c.is_uppercase() {
                return false;
            }
            seen_letter = true;
        }
    }
    seen_letter
}
```

`word.chars().next()` asks for the first character and gives an `Option<char>`, since there may not be one; `if let Some(first) = ...` runs the block only when there is.

`is_shouting` had three bugs sharing one loop. It tested every character, so a space or `!` counted as "not upper case". It used the ASCII-only check, so `É` failed. And it returned `true` when the loop found nothing to object to, which made empty text count as shouting. That last one is worth remembering: "all of them are X" is true of an empty collection, so if the spec says "at least one", you have to check for it yourself.

<!-- stage: stretch2 -->
`as` between `char` and integers is a blunt tool. A `char` is a number up to 0x10FFFF, and `c as u8` keeps the bottom eight bits and discards the rest without complaint. For ASCII that is exactly the character's code, which is why `(c as u8 - b'a')` is a common and correct way to turn a lower-case letter into an index from 0 to 25. The bug was doing it to characters that hadn't been checked. The original code tested `is_alphabetic()`, which says yes to capitals and to every other alphabet, and each kind of wrong input fails differently:

- `'A'` is 65, and `65 - 97` in a `u8` panics with "attempt to subtract with overflow".
- `'é'` is 233, giving index 136: "index out of bounds: the len is 26 but the index is 136".
- `'ţ'` is 355, which truncates to 99, the code for `c`. No panic at all; the table just gains a `c` that isn't in the text.

The third is the reason to check `is_ascii_alphabetic()` *before* the cast, rather than patching the result afterwards with a bounds check.

```rust
pub fn letter_frequencies(text: &str) -> [u32; 26] {
    let mut counts = [0; 26];
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            let index = (c.to_ascii_lowercase() as u8 - b'a') as usize;
            counts[index] += 1;
        }
    }
    counts
}

pub fn most_common_letter(text: &str) -> char {
    let counts = letter_frequencies(text);
    let mut best = 0;
    for (index, &count) in counts.iter().enumerate() {
        if count > counts[best] {
            best = index;
        }
    }
    if counts[best] == 0 {
        '?'
    } else {
        (b'a' + best as u8) as char
    }
}

pub fn letter_percentage(text: &str) -> u32 {
    let total = crate::char_count(text);
    if total == 0 {
        return 0;
    }
    (crate::letter_count(text) * 100 / total) as u32
}
```

In `most_common_letter` one character made the difference: with `>=`, a later letter with an equal count replaces the earlier one, so ties went to the end of the alphabet and text with no letters at all answered `z`. Going back the other way, `(b'a' + best as u8) as char` is fine because `u8` to `char` is the one integer-to-char cast that can never fail. (`enumerate` hands you each position together with its value, which saves indexing inside the loop; `for i in 1..26` works just as well.)

`letter_percentage` is integer arithmetic. `2 / 4` is 0, and 0 times 100 is still 0, so the division has to come last: `letters * 100 / total`. Converting to floating point also works but brings rounding questions with it. Dividing by zero panics for integers, so empty text needs its own early return, and the total has to be characters, not `len()`.

<!-- stage: stretch3 -->
These functions pile several small bugs on top of each other, and the tests peel them off one at a time.

`truncate` had three. `text.len() < max` should be `<=`: text exactly at the limit fits, and the original added an ellipsis to it. The cut kept `max` characters and *then* added the ellipsis, giving `max + 1`; it should keep `max - 1`. And both the measuring and the cutting were in bytes, so `&text[..3]` on "naïve café" panicked in the middle of `ï`. `chars().take(n)` is the character-based way to take the start of a string.

`pad_right` computed `width - text.len()`. Both are `usize`, which has no negative values, so when the text is wider than the column the subtraction panics in a debug build (and in a release build wraps round to an enormous number, which is worse). `saturating_sub` stops at zero, which is exactly the "no padding needed" case.

`rot13` added 13 to the byte with nothing to bring it back into the alphabet, so `x` became the invisible control character `\u{85}`, and it shifted anything alphabetic, so `é` turned into `ö`. The repair is to work with the letter's position in its alphabet: subtract the first letter to get 0 to 25, add 13, wrap with `% 26`, add the first letter back.

```rust
pub fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut result = String::new();
    for c in text.chars().take(max.saturating_sub(1)) {
        result.push(c);
    }
    result.push('…');
    result
}

pub fn pad_right(text: &str, width: usize) -> String {
    let padding = width.saturating_sub(text.chars().count());
    let mut result = text.to_string();
    for _ in 0..padding {
        result.push(' ');
    }
    result
}

pub fn rot13(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for c in text.chars() {
        let rotated = match c {
            'a'..='z' => rotate(c, b'a'),
            'A'..='Z' => rotate(c, b'A'),
            _ => c,
        };
        result.push(rotated);
    }
    result
}

fn rotate(letter: char, first: u8) -> char {
    let position = letter as u8 - first;
    (first + (position + 13) % 26) as char
}
```

The `match` on character ranges does two jobs: it picks the right alphabet, and it guarantees that `letter as u8` in `rotate` is only ever applied to an ASCII letter. That ordering, check and then cast, is the same lesson as the frequency table.

Later you'll see these written more compactly: `text.chars().take(n).collect::<String>()` builds the string without a loop, and `format!("{text:<width$}")` does character-aware padding in one line. An `if` instead of `saturating_sub` is fine too, as long as the comparison happens before the subtraction.
