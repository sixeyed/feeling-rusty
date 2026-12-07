<!-- stage: core -->
Each failing function takes two references and returns one. Read its body: which of the two does the answer actually come out of? The signature has to tell callers that, and nothing more.

---

A lifetime parameter is declared in `<>` after the function name, like a type parameter, and written after the `&` of a reference. Giving an input and the output the same name says the output is borrowed from that input. An input that doesn't share the name is only borrowed for the call itself.

---

Both fixes are on the `pub fn` lines, and the bodies don't change. Each needs one lifetime parameter, used to link the output to exactly one of the inputs: the one the first hint asked about. The compiler's suggestion links it to both.

<!-- stage: stretch1 -->
Read each body again. Which inputs can `easier`'s answer come from? Which can `translate_or`'s, counting the path where the book has no entry? And which input does it never return?

---

One lifetime name can go on more than one input. Then the output is valid for some lifetime that all of them are valid for, so it's treated as valid only for as long as the shortest-lived of them. Only the inputs the answer can come from should carry the name.

---

Both fixes are on the `pub fn` lines. Each signature gets one lifetime, shared by the output and the inputs that can end up in it. Check your list for `translate_or` against the compiler's suggestion: they shouldn't match.

<!-- stage: stretch2 -->
The errors are in the tests, but each test does something reasonable with a phrase book. For each method, ask what its answer is really borrowed from, and compare that with what the signature claims it's borrowed from.

---

A signature that names one lifetime on every reference makes callers keep every input alive, and for `&self`, unchanged, for as long as they use the answer. Rule 3 gives a method's output `self`'s lifetime when none is written. That default is right for one of these methods and wrong for the other.

---

Both fixes are on the methods' `pub fn` lines; neither body changes. `lookup` borrows from the place rule 3 already picks, so its fix is to take annotations away. `first_unknown` borrows from its argument, so it still needs a lifetime, but `self` mustn't be the reference that shares it with the output.

<!-- stage: stretch3 -->
Who owns the `String` that `format!` makes inside each function, and what happens to it when the function returns? Could any change to a signature keep it alive?

---

A lifetime annotation describes how long references already live; it can't make a value live longer. `'static` means valid for the whole program, which a `String` built at run time can't be. When a function makes new text, ownership of it has to go to the caller, as with `due_notice` in Library loans.

---

The fix is in each function's return type, which becomes the owned kind of text, and in the last line, which has to match it. `flashcard`'s lifetime parameter then has nothing left to describe, so it comes off too.
