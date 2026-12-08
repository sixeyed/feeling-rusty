A traveller keeps an English to French phrase book on their phone: a list of `(english, french)` pairs, with lines like `thank you = merci`. Its functions look words up, pick between phrasings and make flashcards, and they answer with words that are already in the book or in what they were given, as borrowed `&str`s, never copies. The bodies are right. The signatures don't always tell the compiler whose words come back, and the compiler errors are the exercise, so read each one to the end.

<!-- stage: core -->
In Library loans, `longest_title(shelf: &[String]) -> &str` handed back a title borrowed from the shelf, and the walkthrough promised that one day you'd see how the compiler knew it came from the shelf. Race results and Playlist said the same of their iterators: no annotation needed, because only one reference was passed in. This is where that gets explained.

Every reference has a *lifetime*: the stretch of the program during which it's valid, which has to end before the value it points at is moved, changed or dropped. Inside a function the compiler works lifetimes out for itself. At a function boundary it can't, because a caller is checked against the function's signature, not its body. So when a function returns a reference, the signature has to say which input it's borrowed from: that tells the caller what to keep alive while they use the answer.

Most of the time nobody writes this down, because of three *elision rules*, which fill in lifetimes you leave out:

1. Each reference in the parameters that has no lifetime written gets one of its own.
2. If there is exactly one lifetime in the parameters, every reference in the output gets it.
3. In a method that takes `&self` or `&mut self`, every reference in the output gets `self`'s lifetime. (Stretch 2.)

If none of them settles the output, the compiler won't guess.

`src/lib.rs` has four functions. Two compile already, by rule 2: each has one reference in, so everything it returns, even both halves of a tuple, is borrowed from that one input:

```rust
pub fn parse_entry(line: &str) -> (&str, &str)   // "thank you = merci" -> ("thank you", "merci")
pub fn first_word(phrase: &str) -> &str           // "où est la gare" -> "où"
```

The other two take two references each and return one, so rule 2 doesn't apply:

```rust
pub fn entry_for(entries: &[(String, String)], word: &str) -> Option<&(String, String)>
pub fn translate(entries: &[(String, String)], english: &str) -> Option<&str>
```

`entry_for` finds the entry with `word` on either side; `translate` finds the French for an English word or phrase. Each answer is borrowed from `entries`, never from the word you looked up. Fix the two signatures so they say so, and leave the bodies alone.

You say it with a lifetime parameter. Here is the shape on a function that isn't in the book:

```rust
fn after<'a>(marker: &str, text: &'a str) -> &'a str
```

Read it aloud as "for some lifetime `'a`, `after` takes a `marker`, and a `text` that is valid for `'a`, and returns a `&str` that is valid for `'a`". The result is borrowed from `text`. `marker` has no name in common with the result, so a caller can drop it as soon as the call returns. A lifetime parameter is a generic parameter, so `<'a>` declares it where `<T>` declares a type, and `&'a str` uses it, as `Vec<T>` uses `T`. The names start with an apostrophe and are usually one letter.

The first build has two errors, one per function:

- **E0106** "missing lifetime specifier", at `entry_for`, with the help "this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `entries` or `word`".
- **E0106** again, at `translate`: "... borrowed from `entries` or `english`".

Each comes with "help: consider introducing a named lifetime parameter" and a suggested signature with `'a` on every reference. Don't take it. It says the answer might be borrowed from the word too, which isn't true, and a caller would then have to keep the word alive for as long as they use the answer. The tests look a word up from a `String` that is dropped before the answer is used, as a phone app would with whatever was typed in, and with the suggested signatures they fail with **E0597** "`typed` does not live long enough". Putting the name on the word instead of the entries is wrong the other way, and gives **E0621** "explicit lifetime required in the type of `entries`".

```rust
let entries = vec![
    (String::from("thank you"), String::from("merci")),
    (String::from("station"), String::from("gare")),
];
translate(&entries, "station")   // Some("gare"), a slice of entries[1].1
translate(&entries, "gare")      // None: it looks up English only
entry_for(&entries, "merci")     // Some(&entries[0])
```

<!-- stage: stretch1 -->
Add this to `lib.rs`:

```rust
pub mod stretch1;
```

The crate stops compiling, core tests included, until `src/stretch1.rs` is fixed. It has two functions for picking what to say:

```rust
pub fn easier(first: &str, second: &str) -> &str
pub fn translate_or(entries: &[(String, String)], english: &str, fallback: &str) -> &str
```

- `easier` takes two ways of saying the same thing and returns the one with fewer words, or `first` if they tie.
- `translate_or` returns the French for `english` if the book has it, and otherwise `fallback`, something the traveller can say instead.

The first build has two errors:

- **E0106** "missing lifetime specifier", at `easier`: "... does not say whether it is borrowed from `first` or `second`".
- **E0106** at `translate_or`: "... borrowed from `entries`, `english`, or `fallback`".

This time the answer can come from more than one input. `easier` returns `first` or `second`, depending on the words in them, and the compiler checks the signature without running the body, so the signature has to cover both. The same lifetime name can go on more than one parameter. `'a` on two inputs means "some lifetime that both are valid for", so the result is treated as valid only for as long as the shorter-lived of the two. That's the cost to the caller: both inputs stay borrowed for as long as the answer is in use. One of the tests picks between a phrase that lives to the end of the test and one that lives inside a block, and uses the answer inside that block.

Give each signature one lifetime, on the output and on each input the answer can come from, and on no other. Check `easier` against that rule, and `translate_or` against the help: the help's suggestion isn't right for `translate_or`, because, as in core, it names an input the answer never comes from, and the tests' callers drop that one early (**E0597** "`typed` does not live long enough"). Naming too few gives **E0621** "explicit lifetime required in the type of ...", naming an input the body does return.

```rust
easier("je voudrais un café", "un café")          // "un café"
easier("bonjour", "salut")                         // "bonjour": a tie goes to the first
translate_or(&entries, "thank you", "pardon ?")    // "merci", from the book
translate_or(&entries, "platform", "pardon ?")     // "pardon ?", the fallback itself
```

<!-- stage: stretch2 -->
Add the next module to `lib.rs`:

```rust
pub mod stretch2;
```

`src/stretch2.rs` makes the phrase book a type: a `PhraseBook` that owns its entries, as a `Vec<(String, String)>`. No struct in this challenge holds a reference; this one owns everything in it.

```rust
pub struct PhraseBook                               // entries private
impl PhraseBook {
    pub fn new() -> PhraseBook                      // an empty book
    pub fn add(&mut self, english: &str, french: &str)
    pub fn lookup(&self, english: &str) -> Option<&str>
    pub fn first_unknown(&self, sentence: &str) -> Option<&str>
}
```

- `lookup` returns the French for an English word, borrowed from the book.
- `first_unknown` returns the first word of `sentence` that the book has no entry for, so the traveller knows what to look up elsewhere. It's borrowed from the sentence: the words of the sentence are the only place it can come from.

Those are the signatures with the lifetimes left out. In the file, someone has written `<'a>` on both methods and put `'a` on every reference, `&'a self` included. The crate compiles this time: a signature that claims more than the body needs is still a valid signature. The trouble is on the other side. A signature is a contract, and callers are checked against it, not against the body. The tests are the callers, and they fail to compile, with three errors in this order:

- **E0597** "`typed` does not live long enough", where a test looks up a word typed into a `String` and drops it before using the answer.
- **E0502** "cannot borrow `book` as mutable because it is also borrowed as immutable", where a test finds an unknown word in a sentence and adds it to the book. The signature says the answer borrows from the book, so the book can't be changed while the answer is in use.
- **E0597** "`book` does not live long enough", where a test drops the book and keeps the unknown word, which is a slice of the sentence.

Each of those is a reasonable thing to do with a phrase book. Don't change the tests: fix the two signatures, and leave the bodies alone.

This is where rule 3 comes in. In a method with `&self`, a returned reference with no lifetime written gets `self`'s, whatever else is passed in. That's right for `lookup`. For `first_unknown` it isn't, and if you take all the annotations off it, the library stops compiling with an error that has no code: "lifetime may not live long enough", with the label "method was supposed to return data with lifetime `'2` but it is returning data with lifetime `'1`". `'1` and `'2` are the compiler's names for lifetimes nobody wrote down: here, those of the sentence and of `self`. Its second help, "consider adding 'move' keyword before the nested closure", is no use here; ignore it. Tying the answer to `self` alone gives **E0621** "explicit lifetime required in the type of `sentence`".

```rust
let mut book = PhraseBook::new();
book.add("where", "où");
book.add("is", "est");
book.lookup("where")                                 // Some("où")
book.add("the", "la");
book.first_unknown("where is the museum")            // Some("museum")
```

<!-- stage: stretch3 -->
Add the last module to `lib.rs`:

```rust
pub mod stretch3;
```

`src/stretch3.rs` makes up text that isn't in any input: a price tag, and a flashcard in the book's own line format.

```rust
pub fn price(cents: u32) -> &str          // 250 -> "2,50 EUR"
pub fn flashcard(english: &str, french: &str) -> &str   // ("thank you", "merci") -> "thank you = merci"
```

The first build has two errors:

- **E0106** "missing lifetime specifier", at `price`, with "this function's return type contains a borrowed value, but there is no value for it to be borrowed from". `price` takes no references at all, so there is nothing a returned `&str` could be borrowed from. The error offers three helps, in this order: the `'static` lifetime, changing the argument to `cents: &u32`, or returning an owned value.
- **E0515** "cannot return reference to local variable `card`", at `&card` in `flashcard`, labelled "returns a reference to data owned by the current function". In Library loans this was a dangling reference; it still is.

`'static` is the lifetime of something valid for the whole run of the program, such as a string literal, whose text is part of the program itself. It isn't the fix for a missing lifetime, and it isn't here. The `String` that `format!` makes belongs to the function and is dropped when it returns, so a reference to it can't be valid for `'static` or for anything else: take the first help and the next build gives E0515 at `&tag`, too. The second help is no better. `&u32` gives the signature an input lifetime, so the E0106 goes, but the text still isn't in `cents`, and you get the same E0515.

`flashcard` shows the same thing from the other side. Someone has already written `<'a>` on it, as the E0106 help would have suggested, and it changed nothing. An annotation describes how references relate to what they borrow from; it can't make a value live any longer.

What both functions return is new text that nobody else owns, so the caller has to own it. The tests keep the results as `String`s, long after the words a flashcard was made from have gone. Change each function to hand its text over instead of a reference to it. Once the return type changes, the last line gets **E0308** "mismatched types"; that is the compiler pointing at the other half of the change.

```rust
price(250)                         // "2,50 EUR"
price(5)                           // "0,05 EUR"
flashcard("thank you", "merci")    // "thank you = merci"
parse_entry(&flashcard("good evening", "bonsoir"))   // ("good evening", "bonsoir")
```
