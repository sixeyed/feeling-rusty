<!-- stage: core -->
Sort the errors into two piles: places where `T` is used but was never declared, and places where a type is out of date. The method bodies don't need to change at all.

---

A type parameter has to be declared before it can be used: `struct Locker<T>` declares it for the struct, `impl<T>` for an `impl` block, and `fn name<T>` for a function. Inside the block, the type is `Locker<T>`, never a bare `Locker`. And once a struct declares `<T>`, some field has to mention `T`, or there was no point declaring it.

---

There are four places to change before the first round of errors clears: the `impl` line, which uses `T` without declaring it; `first_free`, which needs to declare its own `T` after its name; the `contents` field, which still names `Suitcase`; and `new`'s return type, which doesn't say what the locker holds. After that, `store` is the one method whose signature still says `Suitcase`, in two places.

<!-- stage: stretch1 -->
Inside a generic function the compiler won't let you do anything to a `T` that isn't true of every possible type. For each function, which ability does the body use: comparing for equality, putting in order, or making a copy?

---

A bound is written where the type parameter is declared: `fn name<T: SomeTrait>(...)`. `==` needs `PartialEq`; `<` and `>` need `PartialOrd`; a `.clone()` that gives you a `T` from a `&T` needs `Clone`. A bound is also a requirement on the caller: any type passed in has to have that ability, which for your own types means deriving it.

---

Each function needs exactly one bound, and the help line under each error names it. When the library compiles, the last error is in the tests, at the call to `largest` with a row of suitcases. The fix for that goes on the derive line of `Suitcase` in `lib.rs`, not on the function.

<!-- stage: stretch2 -->
For each error, read the "expected" and "found" types. Is anything really missing, or are the right types in the wrong places?

---

`Ticket` must always be written with both its type parameters, in the order the struct declares them. Inside `impl<K, V>`, `K` and `V` are different types, even if a caller later picks the same type for both, which is how the compiler catches a swap. A method can declare a parameter of its own, as `relabel<C>` does, and its return type has to say where `C` ends up.

---

`claim`: the ticket type inside the `Vec` is missing its second parameter. `into_parts`: the signature and the doc comment agree on code first, then item; the tuple in the body is the wrong way round. `relabel`: the body is right, and the return type still claims the new ticket's code is a `K` when the code it was given is a `C`.

<!-- stage: stretch3 -->
Before rewriting a `match`, name its shape. Is it `Some` to `Some` with a change? `Some` to a plain value, with a fallback for `None`? `Some` to `Ok` and `None` to `Err`? `Ok` to `Some` and `Err` to `None`? Each shape has a method.

---

`map` is the `Some`-to-`Some` shape and `unwrap_or` is the fallback shape. `ok_or` turns an `Option` into a `Result`, and `ok()` turns a `Result` into an `Option`. When the step inside a `map` would itself return an `Option`, use `and_then` instead. A `match` nested inside an arm becomes the next method in the chain. And in a function that returns `Result`, `?` works on anything you've already turned into a `Result` with `ok_or`.

---

`weight_in`: one `map` on what `peek` returns. `day_rate`: a `map` on `weight_in`'s answer with an `if` expression as the closure's body, then `unwrap_or` with the empty-locker rate. `ticket_number`: `strip_prefix` gives an `Option`, and the digits' `parse` gives a `Result` that `ok()` turns into an `Option`, so `and_then` joins the two. `claim_by_code`: two steps that can each fail, each turned into a `Result` with `ok_or`; put `?` after the first, so you have the number for the second.
