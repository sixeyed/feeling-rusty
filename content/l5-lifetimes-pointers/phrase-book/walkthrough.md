<!-- stage: core -->
Both answers come out of `entries`: `translate` returns a slice of one entry's French, and `entry_for` a reference to a whole entry. The word you look up is only compared. So the signature names one lifetime and gives it to `entries` and the output:

```rust
pub fn entry_for<'a>(entries: &'a [(String, String)], word: &str) -> Option<&'a (String, String)> {
    // unchanged
}

pub fn translate<'a>(entries: &'a [(String, String)], english: &str) -> Option<&'a str> {
    // unchanged
}
```

The elision rules, which the Rust Reference sets out under "Lifetime elision", are:

1. Every lifetime left out of the parameters becomes a separate lifetime parameter of its own.
2. If the parameters use exactly one lifetime, written or left out, every lifetime left out of the output is that one.
3. If the method's receiver is `&self` or `&mut self`, every lifetime left out of the output is the lifetime of that reference to `self`.

If none of them applies and an output lifetime is left out, that's an error: E0106. `parse_entry` is rule 2 at work: written out in full it's `fn parse_entry<'a>(line: &'a str) -> (&'a str, &'a str)`, and so is every function in Level 2 that returned a slice.

A lifetime parameter is a generic parameter, which is why it sits in `<>` where `T` would. Like a type parameter, the caller's code picks it: at each call, the compiler finds a lifetime that `entries` is valid for and the answer is used within. `english` has a lifetime of its own that nothing else depends on, which is why the tests can drop the typed word straight after the call.

Lifetimes are checked at compile time and change nothing at run time: the generated code for `translate` is the same with or without `'a`. An annotation doesn't change how long anything lives, either. It describes a relationship between references that the body already has, so that callers can be checked against it without reading the body.

The compiler's suggestion, `'a` on all three references, would have compiled the library. It's also a promise you'd regret: the answer would be treated as borrowing the word, so a caller couldn't drop the word while the translation was still in use, and the tests' callers do exactly that.

<!-- stage: stretch1 -->
`easier` can return either phrase, so both get the name. `translate_or` can return a slice of `entries` or the `fallback`, but never `english`:

```rust
pub fn easier<'a>(first: &'a str, second: &'a str) -> &'a str {
    // unchanged
}

pub fn translate_or<'a>(
    entries: &'a [(String, String)],
    english: &str,
    fallback: &'a str,
) -> &'a str {
    translate(entries, english).unwrap_or(fallback)
}
```

`'a` on two inputs doesn't mean the two must live exactly as long as each other. It means "some lifetime both are valid for". At each call, the compiler picks a lifetime that fits inside both arguments' lifetimes, and the result has that one, so it's treated as valid only for as long as the shorter-lived argument. In the test with a long formal phrase and a short casual one in an inner block, the answer can be used inside the block and nowhere after it, even when the formal phrase is the one picked. The compiler doesn't know which one `easier` will return at run time, so it assumes the worst.

That's the cost of a shared name, and it's why only the inputs the answer can come from should have it. `translate_or` shows the rule working inside the body as well as at the boundary: `translate(entries, english)` returns `Option<&'a str>` thanks to core's signature, and `unwrap_or(fallback)` needs `fallback` to be a `&'a str` too, so that either value it returns has the same type.

The E0621 you'd get by naming only `first` comes from the compiler checking the body against the signature: the body returns `second`, and the signature says nothing about how long `second` lives.

`'static` won't do either. It would claim the answer lives for the whole program, and the phrases passed in don't. You'd get "lifetime may not live long enough", once for each input the body returns.

<!-- stage: stretch2 -->
`lookup`'s answer comes from the book's own entries, which is exactly what rule 3 assumes, so the right signature is the one with no annotations at all. `first_unknown`'s answer comes from the sentence, so rule 3 is wrong for it and the link has to be written out:

```rust
impl PhraseBook {
    pub fn lookup(&self, english: &str) -> Option<&str> {
        // unchanged
    }

    pub fn first_unknown<'a>(&self, sentence: &'a str) -> Option<&'a str> {
        // unchanged
    }
}
```

The broken versions were a contract that claimed too much. The body only needed the answer to borrow from one input, but the signature said it borrowed from both, and the compiler holds callers to the signature. With `&'a self` in `first_unknown`, the unknown word counted as a borrow of the book, so the book couldn't be changed or dropped while the word was in use. That's why the test that adds the word to the book got E0502: `add` wants `&mut self`, and you can't have a `&mut` while a `&` is alive. With `english: &'a str` in `lookup`, the translation counted as a borrow of the typed word.

None of the three errors was the caller's fault, and fixing them there, by keeping the word alive longer or copying the answer with `to_string()`, would have hidden the real problem from every future caller. When a borrow error appears in code that calls a function, it's worth reading the function's signature before changing the call.

Rule 3 exists because it's what most methods mean: a getter on `&self` returns something from inside `self`. `first_unknown` is the less common case, and it's where you write the lifetime yourself. `&self` then gets a lifetime of its own, by rule 1, and the book is only borrowed for the call. `lookup<'a>(&'a self, english: &str) -> Option<&'a str>` would also be right: it's what rule 3 fills in.

The struct holds no references, so it needs no lifetime parameter of its own. A struct that does hold a `&str` is the next challenge.

<!-- stage: stretch3 -->
Both functions make text that didn't exist before they ran, so they return it:

```rust
pub fn price(cents: u32) -> String {
    format!("{},{:02} EUR", cents / 100, cents % 100)
}

pub fn flashcard(english: &str, french: &str) -> String {
    format!("{english} = {french}")
}
```

The local `String` is owned by the function and dropped when it returns, and a reference to it would dangle. No signature can change that. An annotation describes how references relate to what they borrow from; it can't make a value live any longer, and it's checked at compile time without changing when anything is dropped. The `'a` already on `flashcard` was the proof. It described the inputs correctly, and the result still wasn't borrowed from them. When a borrow can't be described truthfully, the answer is to stop borrowing and hand over ownership. Returning a `String` moves it, which copies a pointer, a length and a capacity, not the text.

`'static`, the help's first idea for `price`, is right for text that exists for the whole program. A function that returns one of a few fixed words, like `fn yes_or_no(answer: bool) -> &'static str`, can hand out string literals that way, because they're part of the program, not made at run time. Here the text is made at run time, so `'static` only moved the error to E0515. The help offers it because a function with no reference inputs has nothing else to borrow from, not because it's likely to be right; the help itself says it's "uncommon". When E0106 suggests `'static`, the question to ask is the one from core: what is the answer borrowed from? Here, nothing, so it shouldn't be a borrow.

`cents: &u32` gave the signature an input lifetime, which satisfied rule 2, but the text wasn't in `cents` either.

Returning `String` from every function in the challenge would also compile. The address tests in the earlier stages stop it there, because there the text already exists and a copy would be waste. The choice is the one Library loans made: borrow when the answer is already in an input, own when it's new.
