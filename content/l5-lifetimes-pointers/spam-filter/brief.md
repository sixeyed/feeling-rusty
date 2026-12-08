A small mail server runs every incoming message through a spam filter. The filter is a library crate that works and has tests, and it isn't yours: a `Message` type, a `BuiltIn` enum with the two kinds of rule the filter knows, and a `Filter` that holds a list of rules and answers two questions about a message: is it spam, and why. Users now want rules of their own. Your job is to add them the way the crate's authors would, so nobody reading the result can tell where they stopped and you started. This is a bigger challenge than most, because there's a crate to read before you write anything.

<!-- stage: core -->
Before you write anything, find your way round. The crate has four files:

- `src/lib.rs` declares the three modules and re-exports the types callers use, which is why the tests can write `use l5_spam_filter::{BuiltIn, Filter, Message};`.
- `src/message.rs` has `Message`, with three `String` fields, `sender`, `subject` and `body`, and `Message::new(sender, subject, body)`.
- `src/rules.rs` has the `BuiltIn` enum, one variant for each kind of rule, and two methods on it: `flags`, which says whether the rule marks a message as spam, and `describe`, which gives the reason shown to the user.
- `src/filter.rs` has `Filter`, with `new`, `add`, `is_spam` and `reasons`.

Follow one rule through: `BuiltIn::SubjectKeyword` from `Filter::add` to the reason that `reasons` gives back. Notice that `add` puts sender rules at the front of the list and everything else at the back.

Messages with lots of links are getting through. Add a third built-in rule:

```rust
// a new variant of BuiltIn, in rules.rs
TooManyLinks(usize)
```

- It flags a message whose body has more links than the limit it holds. A link is a word of the body, splitting on whitespace, that starts with `http://` or `https://`. `www.shop.example` and `see:https://shop.example` aren't links.
- Its reason is `more than 2 links in the body`, with its own limit in place of 2.
- In the filter it goes with the keyword rules: after the sender rules, in the order it was added.

```rust
let mut filter = Filter::new();
filter.add(BuiltIn::TooManyLinks(2));
let message = Message::new("deals@shop.example", "Today only", "https://a.example https://b.example https://c.example");
filter.is_spam(&message)    // true: 3 links is more than 2
filter.reasons(&message)    // ["more than 2 links in the body"]
```

Until the variant exists, the tests stop with **E0599** "no variant, associated function, or constant named `TooManyLinks` found for enum `BuiltIn` in the current scope", once for each place they use it. So the core tests don't compile yet; that is where you start.

Add the variant and the library itself stops compiling, with three errors, in this order:

1. **E0004** "non-exhaustive patterns: `BuiltIn::TooManyLinks(_)` not covered", at the `match` in `add` in `filter.rs`.
2. **E0004** "non-exhaustive patterns: `&BuiltIn::TooManyLinks(_)` not covered", at the `match` in `flags` in `rules.rs`.
3. The same again, at the `match` in `describe`.

The last two have a `&` because they match on `self`, which is a `&BuiltIn`.

A `match` has to cover every value of the type it matches on, so a new variant breaks every `match` on the enum, wherever it is. That's the lesson of this stage: the compiler hands you the list of places to change. Each error's help suggests an arm ending in `=> todo!()`. That compiles, and then panics when the arm runs, so treat it as a placeholder, not an answer.

The crate has unit tests of its own, beside the code. `cargo test --lib` runs them; keep them passing.

<!-- stage: stretch1 -->
Every new rule so far has meant changing the crate: a variant, and an arm in every `match`. That's fine for the filter's own rules. It's no good for users, who want to write rules the crate has never heard of, in their own code. A closed set of kinds is an enum; an open one is a trait.

In `rules.rs`, add the trait, above the enum:

```rust
pub trait Rule {
    fn flags(&self, message: &Message) -> bool;
    fn describe(&self) -> String;
}
```

and make `BuiltIn` implement it: its `flags` and `describe` become its `impl Rule`. The enum stays, for the built-in rules; the trait arrives beside it. Then add a second rule type, in `rules.rs` too:

```rust
pub struct BodyPhrase                               // one private field: the phrase
impl BodyPhrase {
    pub fn new(phrase: &str) -> BodyPhrase
}
impl Rule for BodyPhrase
```

- It flags a message whose body contains the phrase, in any case. Its reason is `body contains "act now"`, with its phrase in the quotes.

Now the filter has to hold rules of different types in one list. A `Vec` holds one type. So did Hire shop's `Fleet`, and Hire shop said a fleet of ladders and vans together would need *trait objects*. This is them. `dyn Rule` means "some type that implements `Rule`, and which one isn't known until the program runs". A `Box<dyn Rule>` is an owned pointer to a value whose exact type is hidden behind the trait. The pointer is needed because values of different types have different sizes, and a `Vec`'s items must all be the same size; a `Box<dyn Rule>` is always the same size, whatever rule it points at. (`Box` gets a challenge of its own next, in Pocket calculator.) `Box::new` puts any value in a box, and a box of a type that implements `Rule` turns into a `Box<dyn Rule>` wherever one is expected. The tests do it like this:

```rust
let rules: Vec<Box<dyn Rule>> = vec![
    Box::new(BuiltIn::SubjectKeyword(String::from("prize"))),
    Box::new(BodyPhrase::new("claim it")),
    Box::new(Shouting),
];
```

`Shouting` is a rule type of the tests' own, which flags a subject written in capitals. The crate has never seen it, and that's the point.

In `filter.rs`, the filter's list becomes a list of boxed rules, and it gets a second way in:

```rust
impl Filter {
    pub fn add(&mut self, rule: BuiltIn)               // as before, sender rules at the front
    pub fn add_rule(&mut self, rule: Box<dyn Rule>)    // any rule, after the rules already added
}
```

Keep `add` taking a `BuiltIn`, and keep what it does with sender rules: core's tests use it, and must still pass. `is_spam` and `reasons` work as before, for every kind of rule.

Finally, add `Rule` and `BodyPhrase` to the `pub use` line in `lib.rs`. Until you do, the tests stop with **E0432** "unresolved imports `l5_spam_filter::BodyPhrase`, `l5_spam_filter::Rule`".

Errors you may meet on the way:

- **E0782** "expected a type, found a trait", if the list is a `Vec<Rule>`. A trait isn't a type; the help adds `dyn`.
- **E0277** "the size for values of type `(dyn Rule + 'static)` cannot be known at compilation time", if it's a `Vec<dyn Rule>`, with the help "the trait `Sized` is not implemented for `(dyn Rule + 'static)`". `Sized` is the trait every type has whose size is known when the program is compiled, which is nearly all of them. `dyn Rule` hasn't got one size, so it isn't `Sized`.
- **E0308** "mismatched types", "expected `Box<dyn Rule>`, found `BuiltIn`", if `add` pushes a rule without boxing it.

The `+ 'static` in those messages is added for you. A trait object in a box is `'static` unless you say otherwise: it may not hold a reference that is valid for less than the whole program (`'static` is the lifetime you met in Phrase book), so a boxed trait object must own what it uses. That's why `BodyPhrase` keeps its own `String`. Give it a borrowed `&'a str` field instead, as you did in Timetable, and the test that drops its phrase's `String` fails with **E0597** "`typed` does not live long enough", with "coercion requires that `typed` is borrowed for `'static`" and the note "due to object lifetime defaults, `Box<dyn Rule>` actually means `Box<(dyn Rule + 'static)>`".

```rust
let mut filter = Filter::new();
filter.add(BuiltIn::SubjectKeyword(String::from("free")));
filter.add_rule(Box::new(BodyPhrase::new("act now")));
filter.add_rule(Box::new(Shouting));
filter.add(BuiltIn::BlockedSender(String::from("deals@shop.example")));
filter.reasons(&Message::new("deals@shop.example", "FREE SHOES", "Act now!"))
// ["from blocked sender deals@shop.example", "subject contains \"free\"",
//  "body contains \"act now\"", "shouting subject"]
```

<!-- stage: stretch2 -->
The team wants to know which rules earn their keep: for a batch of messages, how many each rule flags. A colleague has written the method for it. Add it to the `Rule` trait in `rules.rs`, as it is:

```rust
    /// How many of `messages` this rule flags.
    fn count_flagged<'m>(&self, messages: impl IntoIterator<Item = &'m Message>) -> usize {
        messages
            .into_iter()
            .filter(|message| self.flags(message))
            .count()
    }
```

It's a default method, as in Hire shop, so every rule has it without writing it, the tests' `Shouting` included. `impl IntoIterator<Item = &'m Message>` takes anything a `for` loop could go through to get `&Message`s: a `&Vec<Message>`, an iterator such as `messages.iter()`, or an array of references. The tests use all three, on `BuiltIn`, `BodyPhrase` and `Shouting`:

```rust
BodyPhrase::new("act now").count_flagged(&messages)          // a &Vec<Message>
rule.count_flagged(messages.iter().take(2))                   // an iterator
rule.count_flagged([&messages[3], &messages[0]])              // an array of references
```

Then add the report to the filter, in `filter.rs`:

```rust
impl Filter {
    pub fn tally(&self, messages: &[Message]) -> Vec<(String, usize)>
}
```

- `tally` gives, for each rule in the order they're checked, the rule's reason text and how many of `messages` it flags.

```rust
filter.tally(&messages)
// [("from blocked sender deals@shop.example", 2), ("subject contains \"prize\"", 2), ("shouting subject", 2)]
```

Until the method and `tally` exist, the tests stop with **E0599** "no method named `count_flagged` found for enum `BuiltIn` in the current scope" (and for `BodyPhrase` and `Shouting`), and "no method named `tally` found for struct `l5_spam_filter::Filter`".

Paste the method in and the crate stops compiling. Every error is **E0038** "the trait `Rule` is not dyn compatible", at the places `filter.rs` uses `dyn Rule`, and there are a lot of them. The note under each names the method: "...because method `count_flagged` has generic type parameters". `impl Trait` in a parameter is a type parameter without a name, as Sale day said of `impl Fn`, so `count_flagged` is a generic method.

Not every trait can be a trait object. A `dyn Rule` works by carrying, beside the pointer to the value, a pointer to a table made when the program is compiled: for each type that implements `Rule`, one entry per method, pointing at that type's code for it. A generic method isn't one piece of code, but one for each type it's called with, so there's nothing to put in its entry.

The errors come with three helps. None is the way through: moving `count_flagged` to another trait means the tests, which import only `Rule`, can't call it; an enum of the rule types is the closed set you've just left, and could never hold the tests' `Shouting`; and `Box<Self>` isn't a trait object. The trait keeps the method exactly as written, for every type that implements it, and the filter keeps holding `Box<dyn Rule>`. What you need is to leave `count_flagged` out of `dyn Rule`'s table. A method can have a `where` clause of its own, and `Self` in a trait means whichever type is implementing it; stretch 1's E0277 told you which trait every ordinary type has and `dyn Rule` doesn't.

Once it compiles again, `tally` is next. A method kept out of the table can't be called on a trait object, so calling `count_flagged` on the filter's rules fails, with an error that has no code: "the `count_flagged` method cannot be invoked on a trait object", pointing at "this has a `Sized` requirement". Write `tally` with what a `dyn Rule` does have.

<!-- stage: stretch3 -->
Some rules are too small to deserve a type: "no subject", "body longer than 2,000 characters". The team wants to hand the filter a closure. In Sale day, closures couldn't go in one `Vec`, because each has a type of its own, and the walkthrough said storing mixed closures needed trait objects. `Fn` is a trait, so it has trait objects too: a `Box<dyn Fn(&Message) -> bool>` holds any closure that takes a `&Message` and returns a `bool`, and all such boxes are one type.

In `filter.rs`:

```rust
impl Filter {
    pub fn add_fn(&mut self, description: &str, check: Box<dyn Fn(&Message) -> bool>)
}
```

- The closure flags a message when it returns `true`, and `description` is the reason given for it. Like `add_rule`, it goes after the rules already added.

Until `add_fn` and `sender_rule` (below) exist, the tests stop with **E0432** "unresolved import `l5_spam_filter::sender_rule`" and **E0599** "no method named `add_fn` found for struct `l5_spam_filter::Filter` in the current scope".

The filter still has one list, of `Box<dyn Rule>`, and a closure isn't a `Rule`: it has nothing to give `describe`. The tests put several different closures and built-in rules into one filter, and check that the reasons come back in the order the rules went in.

```rust
let longest = 40;
filter.add_fn("no subject", Box::new(|message| message.subject.is_empty()));
filter.add(BuiltIn::SubjectKeyword(String::from("prize")));
filter.add_fn("long body", Box::new(move |message| message.body.len() > longest));
```

If you keep a boxed closure in a struct field, say `check`, then `self.check(message)` looks for a method called `check` and fails with **E0599** "no method named `check` found for reference `&...`", with the help "to call the trait object stored in `check`, surround the field access with parentheses".

Then a function that makes a rule, in `rules.rs`, and add it to the `pub use` line in `lib.rs`:

```rust
pub fn sender_rule(pattern: &str) -> Box<dyn Fn(&Message) -> bool>
```

- A pattern that starts with `@` matches every sender at that domain: `@bargains.example` matches `deals@bargains.example` but not `deals@notbargains.example`.
- Any other pattern matches one address.
- Both ignore case.

Which closure you return depends on the pattern, which isn't known until the program runs: two different closures, one from each branch of an `if`. Sale day's `impl Fn` return type can't do that. It means one particular type, and two closures are two types. With `impl Fn(&Message) -> bool` as the return type you get **E0282** "type annotations needed" at the first closure's parameter, and once the parameters have their type written, as `|message: &Message|`, **E0308** "`if` and `else` have incompatible types", with the note "no two closures, even if identical, have the same type". Putting the `if` in a `let` with no type and returning the variable goes the same way, E0282 and then E0308, because each branch is then a `Box` of its own closure's type: "expected `Box<{closure@...}>`, found `Box<{closure@...}>`".

The returned box is `'static`, like every boxed trait object you've written, so the closure has to own what it uses, and the tests drop the `String` they made a rule from before using the rule. A closure that borrows a local variable gives E0373, "closure may outlive the current function, but it borrows `pattern`, which is owned by the current function", with your variable's name in place of `pattern`; you met it, and `move`, in Sale day. A closure that keeps the `pattern` parameter itself gives "lifetime may not live long enough", with "returning this value requires that `'1` must outlive `'static`". Its help suggests adding `+ '_` to the return type. Don't: that ties the rule to the caller's string, and the tests that drop it no longer compile.

```rust
let rule = sender_rule("@bargains.example");
rule(&Message::new("Sales@Bargains.Example", "Hi", "Hi"))    // true
filter.add_fn("from bargains.example", sender_rule("@bargains.example"));
```
