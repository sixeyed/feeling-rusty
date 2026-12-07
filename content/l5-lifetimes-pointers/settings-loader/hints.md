<!-- stage: core -->
The enum's job was to give every failure one type that `?` could convert into, which is why it needed a `From` impl for each standard error. Once the functions return a type that every error already converts into, what is left of that job, and what is left to do by hand?

---

The standard library's blanket `impl From<E> for Box<dyn Error>`, for any `E` that implements `Error`, does what each of the starter's `From` impls did, for every error type at once: `ParseIntError` and `ParseBoolError` included. `From<&str>` and `From<String>` do the same for messages, through `.into()` or `?`. The messages to keep are already written down, in the enum's `Display` impl.

---

The return types of `load`, `apply_line` and `number` change first. Then, in `apply_line` and `number`, look at each place that builds a variant: the variants that only wrapped a standard error need nothing in their place, because `?` already boxes the error; the others become the message from that variant's `Display` arm, made with `format!` and boxed. Last, the enum, its `Display` impl, the `From` impls and the imports they used are deleted.

<!-- stage: stretch1 -->
Anything goes in the box if it implements `Error`. Read the trait in the brief: what must a type have before it can implement `Error`, and which of `Error`'s own methods does each of the two types need to write?

---

`Debug` and `Display` are supertraits of `Error`, so each type needs both, and then `impl Error for OutOfRange {}` is complete, because every method has a default. `BadNumber` overrides `source`. A `From` impl can't build a `BadNumber`, because a `ParseIntError` doesn't know which key it came from; `map_err` with a closure can, as Paint mixer's walkthrough said.

---

The two structs and their impls go in `src/lib.rs`, beside `Settings`. `OutOfRange`'s `Display` writes the sentence core's out-of-range message used, from its fields; `BadNumber`'s `source` lends out its `cause` field. The loader only changes in `number`: the parse gets a step before its `?` that wraps the parse error with the key, and the range check returns a boxed `OutOfRange` instead of a message.

<!-- stage: stretch2 -->
`load_or_default` has to look at each failure before deciding whether to stop, so it can't be built on `load`, which stops at the first. For `advice`, the tests' lookalike error has the same message as an `OutOfRange`; what does an error have that a lookalike can't fake?

---

`err.is::<OutOfRange>()` answers yes or no; `err.downcast_ref::<OutOfRange>()` gives `Some(&OutOfRange)`, with fields you can read, or `None`. Both are methods on `dyn Error + 'static`, and a `Box<dyn Error>` reaches them through its deref. An `if let ... else if let ... else` asks one question after another.

---

`load_or_default` is `load`'s loop over `apply_line`, except that a failed line's error is looked at instead of being passed straight on with `?`: only an `OutOfRange` is let go. In `advice`, each type that gets advice of its own is one `downcast_ref` branch that formats from the fields, and the last branch, for every other error, is its message.

<!-- stage: stretch3 -->
`load` and `apply_line` don't change at all. Every boxed error leaves the crate through one place: which one, and what does that place need to know to give each error its variant?

---

`Box<dyn Error>`'s `downcast::<T>()` takes the box and gives back `Ok(Box<T>)` or, if the error isn't a `T`, `Err` with the same box, ready to try again; `*` moves the value out of a `Box<T>`, as in Pocket calculator. `downcast_ref` plus `clone` works too. A `From<Box<dyn Error>>` impl for `LoadError` is what lets `?` convert at the boundary, as Paint mixer's `From` impls did for `OrderError`.

---

The enum, the `From` impl and `read_settings` all go in `src/stretch3.rs`. `from` is a series of tries, one for each precise variant, and `Other` is what's left when every try has failed; its message comes from the error's `Display`. `read_settings` is a single line built on `load`.
