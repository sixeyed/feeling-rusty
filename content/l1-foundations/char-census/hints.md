<!-- stage: core -->
Take the failures one at a time and compare `left` (what the code said) with `right` (what was expected). "naïve café" is 10 characters and the code says 12: which two characters could be counted twice? For `widest_line`, trace the loop by hand for the input `"ab\ncde"` and watch what happens to the final line.

---

`text.len()` and `text.bytes()` work in bytes, and any character outside plain ASCII takes more than one byte. `text.chars()` gives you whole characters, and `.chars().count()` counts them. A `char` has methods that understand every alphabet, such as `c.is_alphabetic()`. For splitting text, `text.split(' ')` cuts at every single space, so two spaces in a row produce an empty "word" in between; `text.split_whitespace()` treats any run of spaces, tabs and line breaks as one separator. `text.lines()` gives you the lines one at a time.

---

`char_count`: return `text.chars().count()`. `letter_count`: loop over `text.chars()` instead of `text.bytes()` and test each one with `c.is_alphabetic()`. `word_count`: `text.split_whitespace().count()`. `widest_line`: the loop only compares `current` with `widest` when it sees `'\n'`, so a last line with no line break after it is never measured. Either do the comparison once more after the loop, or rewrite it as `for line in text.lines()` and measure each line with `line.chars().count()` (not `line.len()`).

<!-- stage: stretch1 -->
Read the panic messages in full; two of them more or less name the bug. Then look at how each function gets hold of "the first character", and ask what it is really getting. For `is_shouting`, list which characters in `"WATCH OUT!"` the loop objects to.

---

`&word[..1]` slices by *byte* position, not character position, and Rust panics if a slice would cut a character in half or run past the end. `word.as_bytes()[0]` is the first byte, and turning one byte of a two-byte character into a `char` gives you a different character entirely. Work with `word.chars()` instead. To upper-case a `char` in any alphabet use `c.to_uppercase()`; it returns a sequence of chars rather than a single one (a few characters become two when upper-cased), so add it to a `String` with `result.extend(c.to_uppercase())`. `c.is_uppercase()` and `c.is_alphabetic()` are the any-alphabet versions of the ASCII checks.

---

`capitalise`: build a `String` by looping `for (i, c) in word.chars().enumerate()`; when `i == 0` use `result.extend(c.to_uppercase())`, otherwise `result.push(c)`. An empty word then needs no special case. `initials`: loop over `name.split_whitespace()` so there are no empty words, and take the first char of each with `if let Some(first) = word.chars().next() { ... }` (`next()` gives an `Option`, as `get` does on a slice). `is_shouting`: skip any `c` that isn't `is_alphabetic()`; return `false` on a letter that isn't `is_uppercase()`; and keep a `seen_letter` bool to return at the end instead of `true`.

<!-- stage: stretch2 -->
For `letter_frequencies`, take one character at a time and do the arithmetic by hand: what number is `'A' as u8`, and what happens when you subtract `b'a'` (97) from it in a type that can't go below zero? For `letter_percentage`, work out `2 / 4 * 100` the way integer division does it, one step at a time.

---

`c as u8` keeps only the lowest byte of the character's number. For ASCII that is the character itself, but for anything else it's a meaningless leftover: `'ţ'` is number 355, which becomes 99, the code for `c`. So check `c.is_ascii_alphabetic()` *before* casting, and fold the case with `c.to_ascii_lowercase()`. In `most_common_letter`, look hard at the comparison operator and think about which letter wins when two counts are equal. Integer division throws away the remainder, so `letters / total` is 0 unless every character is a letter, and dividing by zero panics.

---

`letter_frequencies`: change the test to `c.is_ascii_alphabetic()` and compute the index as `(c.to_ascii_lowercase() as u8 - b'a') as usize`. `most_common_letter`: `>=` lets a later letter replace an earlier one with the same count, so use `>`; then after the loop, if `counts[best]` is 0 nothing was found, so return `'?'`. `letter_percentage`: use `text.chars().count()` for the total, return 0 early if the total is 0, and multiply before dividing: `letters * 100 / total`.

<!-- stage: stretch3 -->
Each function measures the text and then does arithmetic with the measurement. Check both halves: is it measuring the right thing, and can the arithmetic go wrong for some inputs? For `truncate`, count the characters in the wrong output `"hello …"`. For `rot13`, work out by hand what `'x' as u8 + 13` is and whether that is still a letter.

---

`text.len()` is bytes again, and `&text[..max]` is a byte slice that panics if it lands inside a character. `text.chars().take(n)` gives the first `n` characters safely. A `usize` can't be negative, so `width - text.len()` panics when the text is wider than `width`; `a.saturating_sub(b)` stops at zero instead. For `rot13`, only the 52 ASCII letters should move, and they have to wrap: find the letter's position in the alphabet (0 to 25), add 13, and use `% 26` to bring it back into range. `match c { 'a'..='z' => ..., 'A'..='Z' => ..., _ => c }` separates the three cases.

---

`truncate`: compare `text.chars().count() <= max` (note `<=`: text exactly at the limit fits). Otherwise build the result from the first `max - 1` characters, pushing each `c` from `text.chars().take(max - 1)`, then push `'…'`. `pad_right`: `let padding = width.saturating_sub(text.chars().count());`. `rot13`: for a lower-case letter the new character is `(b'a' + (c as u8 - b'a' + 13) % 26) as char`; the upper-case arm is the same with `b'A'`; any other character is pushed unchanged. Casting to `u8` is safe here only because the `match` arm has already guaranteed the character is ASCII.
