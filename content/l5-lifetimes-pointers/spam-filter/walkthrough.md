<!-- stage: core -->
Adding the variant is one line. The compiler then finds the three `match`es that have to learn about it, in two files, and refuses to build until each one does.

```rust
// rules.rs: the enum
/// Flags a message whose body has more than this many links.
TooManyLinks(usize),

// rules.rs: in flags
BuiltIn::TooManyLinks(limit) => count_links(&message.body) > *limit,

// rules.rs: in describe
BuiltIn::TooManyLinks(limit) => format!("more than {limit} links in the body"),

// rules.rs: beside contains_ignoring_case
/// How many words in `text` are links: words that start with `http://` or
/// `https://`.
fn count_links(text: &str) -> usize {
    text.split_whitespace()
        .filter(|word| word.starts_with("http://") || word.starts_with("https://"))
        .count()
}

// filter.rs: in add
BuiltIn::SubjectKeyword(_) | BuiltIn::TooManyLinks(_) => false,
```

`match self` matches on a `&BuiltIn`, so `limit` is a `&usize`, and `*limit` reads the number. `>` is the rule as the brief states it: exactly the limit is still fine.

That is what a closed set gives you. An enum lists every kind of rule there will ever be, so the compiler can check that each `match` handles all of them, and when a kind is added it finds every place that needs a decision. In `add`, that decision was real: which end of the list does a link rule go to? The compiler couldn't answer it, but it made sure you were asked.

A `_ =>` arm would have compiled too, and in `add` it would even have done the right thing. But it answers for every variant that will ever be added, without anyone being asked. The crate names each variant, so the next person to add one is told where to look, as you were.

The cost is the other side of the same fact. Each new kind of rule means changing this crate: the enum and every `match` over it. A new *operation*, such as another method on `BuiltIn`, is cheap: one more `match`, and every variant is handled in one place. An enum is the right tool when the set of kinds is closed and you want the compiler to check every `match` over it. Users with rules of their own need the set open, and that's the next stage.

<!-- stage: stretch1 -->
The trait says what every rule can do; `BuiltIn`'s methods become its implementation, unchanged, and `BodyPhrase` is the first rule that isn't a variant.

```rust
pub trait Rule {
    fn flags(&self, message: &Message) -> bool;
    fn describe(&self) -> String;
}

impl Rule for BuiltIn {
    // flags and describe, as they were, without `pub`
}

#[derive(Debug, Clone, PartialEq)]
pub struct BodyPhrase {
    phrase: String,
}

impl BodyPhrase {
    pub fn new(phrase: &str) -> BodyPhrase {
        BodyPhrase {
            phrase: phrase.to_string(),
        }
    }
}

impl Rule for BodyPhrase {
    fn flags(&self, message: &Message) -> bool {
        contains_ignoring_case(&message.body, &self.phrase)
    }

    fn describe(&self) -> String {
        format!("body contains \"{}\"", self.phrase)
    }
}

// filter.rs
pub struct Filter {
    rules: Vec<Box<dyn Rule>>,
}

// in add: self.rules.insert(0, Box::new(rule)) and self.rules.push(Box::new(rule))

pub fn add_rule(&mut self, rule: Box<dyn Rule>) {
    self.rules.push(rule);
}
```

Hire shop's `Fleet<T>` and Museum labels' generic impls were generic: the compiler made a separate copy of the code for each type it was used with, and every call went straight to that type's method. That's *static dispatch*, through *monomorphised* copies. It's fast and can be inlined, but each `Fleet` holds one type, fixed when the program is compiled.

Hire shop said a fleet of ladders and vans together would need trait objects; the filter's list is that fleet. A `Box<dyn Rule>` is two pointers: one to the value, which `Box::new` put on the heap, and one to a *vtable*, a table made at compile time for each type that implements `Rule`, holding pointers to that type's `flags`, its `describe` and its drop code, with its size. `rule.flags(message)` looks the function up in the table and calls it. That's *dynamic dispatch*: which code runs is decided while the program runs. It costs a little: an indirect call the compiler can't inline, and a heap allocation for each box (except for a value that takes no space, like `Shouting`, which needs none). In return, one compiled copy of `is_spam` handles every rule type there will ever be, including the tests' `Shouting`, which this crate has never seen, and the code is smaller than a copy per type.

Look at `add`: it still matches on the enum, because it's given a `BuiltIn` and can see which kind. Once a rule is in a box, its type is gone. You can call `Rule`'s methods on it, and nothing else: no `match`, no fields. Anything the filter wants to ask every rule has to be a method of the trait. The enum stays where it's good, for the built-in rules.

<!-- stage: stretch2 -->
One `where` clause on the method, and `tally` written with `flags`:

```rust
    /// How many of `messages` this rule flags.
    fn count_flagged<'m>(&self, messages: impl IntoIterator<Item = &'m Message>) -> usize
    where
        Self: Sized,
    {
        messages
            .into_iter()
            .filter(|message| self.flags(message))
            .count()
    }

// filter.rs
pub fn tally(&self, messages: &[Message]) -> Vec<(String, usize)> {
    self.rules
        .iter()
        .map(|rule| {
            let flagged = messages
                .iter()
                .filter(|message| rule.flags(message))
                .count();
            (rule.describe(), flagged)
        })
        .collect()
}
```

A trait object's vtable has one entry per method, fixed at compile time. `count_flagged` takes `impl IntoIterator`, a type parameter, so it's compiled once for each type it's called with: once for `&Vec<Message>`, once for `Take<Iter<Message>>`, once for an array. There's no single function to point at, and the set depends on callers the compiler hasn't seen.

So a trait can be used as `dyn Trait` only if it's *dyn compatible*. In practice that means:

- no method has type parameters, including `impl Trait` parameters (lifetime parameters, like `'m`, are fine)
- no method returns `Self`, or takes it as a parameter other than `self`: a caller holding a `dyn Rule` doesn't know which type that is, or its size
- every method has a `self` receiver, such as `&self`; a `fn new() -> Self` has nothing to be called through
- the trait doesn't have `Sized` as a supertrait, as in `trait Rule: Sized`, because a `dyn Rule` is never `Sized`

`where Self: Sized` on a method is the way out for one method. `dyn Rule` isn't `Sized`, so the method doesn't apply to it, and it's left out of the table. Every ordinary type still has it, which is why the tests can call it on `BuiltIn` and `Shouting`. Through a box, it isn't there, which is why `tally` uses `flags`, the method the table does have.

The standard library does exactly this. `Iterator`'s `map`, `filter` and the rest are generic, and each carries `where Self: Sized`, so `Box<dyn Iterator<Item = T>>` is allowed. Putting the bound on the trait instead, `trait Rule: Sized`, makes the whole trait unusable as an object: the same E0038.

<!-- stage: stretch3 -->
A closure isn't a `Rule`, so a small struct makes it one, and `add_fn` boxes that struct into the list with everything else.

```rust
pub struct FnRule {
    description: String,
    check: Box<dyn Fn(&Message) -> bool>,
}

impl Rule for FnRule {
    fn flags(&self, message: &Message) -> bool {
        (self.check)(message)
    }

    fn describe(&self) -> String {
        self.description.clone()
    }
}

pub fn sender_rule(pattern: &str) -> Box<dyn Fn(&Message) -> bool> {
    let pattern = pattern.to_lowercase();
    if pattern.starts_with('@') {
        Box::new(move |message| message.sender.to_lowercase().ends_with(&pattern))
    } else {
        Box::new(move |message| message.sender.eq_ignore_ascii_case(&pattern))
    }
}

// filter.rs; FnRule::new copies the description into a String
pub fn add_fn(&mut self, description: &str, check: Box<dyn Fn(&Message) -> bool>) {
    self.add_rule(Box::new(FnRule::new(description, check)));
}
```

`(self.check)(message)` needs the brackets: without them, Rust looks for a method called `check`. The parameter type of `|message|` comes from the return type: the compiler knows the box must hold a `Fn(&Message) -> bool`.

This is the answer to Sale day's last paragraph. Every closure has its own type, so `vec![closure_a, closure_b]` can't compile, but `Box<dyn Fn(&Message) -> bool>` is one type, whatever closure is inside. The same goes for the two branches of `sender_rule`'s `if`: each makes a different closure, and boxing them gives both branches one type. Matching the domain with the `@` kept on is what stops `notbargains.example` from counting.

`impl Fn` and `Box<dyn Fn>` both hide a closure's type, in different ways. `impl Fn` in a return type is one hidden type, chosen by the function's body: calls are dispatched statically, nothing is allocated, and the closure can be inlined. Use it when a function always returns the same closure. `Box<dyn Fn>` is any closure type: calls go through the vtable, and boxing a closure allocates, unless it captures nothing and so takes no space. Use it when the choice is made at run time, or when different closures have to live in one collection.

`move` makes each closure own its `pattern`. The box is `'static`, so the closure can't borrow anything that may go away; a lower-case copy that the closure owns is both what the comparison needs and what the box allows.
