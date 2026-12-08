A pocket calculator keeps the sum you're keying in as a tree: `(2 + 3) * 4` is a multiplication whose left side is an addition. The library behind it has the tree type, the code that works a calculation out, and later a display, a paper tape and memories. The code is right, but the types aren't, and the compiler errors are the exercise. There's no parser: the tests build every calculation in code.

<!-- stage: core -->
In Spam filter, a `Box<dyn Rule>` was "an owned pointer to a value whose exact type is hidden", and `Box` was promised a challenge of its own. This is it, starting with a box whose type isn't hidden at all.

`src/lib.rs` has a calculation type, `Expr`, and the errors a calculation can end in:

```rust
pub enum Expr {
    Number(i64),
    Add(Expr, Expr),     // left + right
    Sub(Expr, Expr),     // left - right
    Mul(Expr, Expr),     // left * right
    Div(Expr, Expr),     // left / right, rounding towards zero
}

pub enum CalcError {
    DivisionByZero,
    Overflow,            // a result too big, or too far below zero, for an i64
}

impl Expr {
    pub fn sum(left: Expr, right: Expr) -> Expr          // builds an Add
    pub fn difference(left: Expr, right: Expr) -> Expr   // builds a Sub
    pub fn product(left: Expr, right: Expr) -> Expr      // builds a Mul
    pub fn quotient(left: Expr, right: Expr) -> Expr     // builds a Div
    pub fn eval(&self) -> Result<i64, CalcError>
}
```

`eval` works a calculation out. Dividing by zero, or a result that doesn't fit in an `i64`, is an `Err`, never a panic: a calculator shows `Error`, it doesn't switch itself off. If both sides of an operation have no answer, the left side's error is the one you get.

The first build has one error:

- **E0072** "recursive type `Expr` has infinite size", labelled "recursive without indirection" at one of the `Expr` fields, with the help "insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle".

To lay out an enum, the compiler needs its size, and an `Add` holds two whole `Expr`s, each of which might be an `Add`. Its suggestion is a `Box`, and this time the compiler is right: take it. Not `&`, which would need a lifetime and somebody else to own every operand, and not `Rc`, which is later in this level. The help shows the change on one field only, and the error comes back, one field at a time, until every field that holds an `Expr` has been changed.

A `Box<T>` is a pointer to a `T` on the heap, and the box is that value's only owner: when the box is dropped, so is the value, and its memory is freed. Here are both new pieces of syntax, on things that aren't calculations:

```rust
let parcel: Box<u32> = Box::new(500);    // 500 goes on the heap; parcel points at it
let heavier = *parcel + 20;               // * reads the value the box points at

enum Doll {
    Solid,
    Hollow(Box<Doll>),    // a doll with another doll inside
}
```

Once the enum compiles, the next build has **E0308** "arguments to this enum variant are incorrect", once for each constructor, with "expected `Box<Expr>`, found `Expr`" for each argument and the help "store this in the heap by calling `Box::new`". That help is right too. `eval` needs no change at all: `left.eval()` works on a boxed `left` (stretch 3 says why).

The tests build calculations both ways, so the variants have to hold two boxes each:

```rust
Expr::Add(Box::new(Expr::Number(2)), Box::new(Expr::Number(3))).eval()   // Ok(5)
Expr::product(Expr::sum(Expr::Number(2), Expr::Number(3)), Expr::Number(4)).eval()   // Ok(20)
Expr::quotient(Expr::Number(1), Expr::Number(0)).eval()   // Err(CalcError::DivisionByZero)
```

<!-- stage: stretch1 -->
Add this to `lib.rs`:

```rust
pub mod stretch1;
```

The crate stops compiling, core tests included, until `src/stretch1.rs` is fixed. It has two functions:

```rust
pub fn render(expr: &Expr) -> String
pub fn undo(expr: Expr) -> Expr
```

- `render` writes a calculation the way the display shows it, with `+`, `-`, `*` and `/` between the sides, and any side that is itself an operation in brackets. It's only lent the calculation.
- `undo` takes back the last operation keyed in: `left op right` goes back to `left`, and `right` is thrown away. A plain number has nothing to take back. It's given the calculation, and gives back what's left of it.

```rust
render(&Expr::product(Expr::sum(n(2), n(3)), n(4)))   // "(2 + 3) * 4"
render(&Expr::difference(n(2), n(-3)))                 // "2 - -3"
undo(Expr::product(Expr::sum(n(2), n(3)), n(4)))       // Expr::sum(n(2), n(3))
undo(n(7))                                             // n(7)
```

(`n` is the tests' shorthand for `Expr::Number`.)

`*` on a box is the value inside, as in core. If you own the box, `*` can also move that value out of it, and then the box is gone and its heap memory freed:

```rust
let parcel: Box<String> = Box::new(String::from("books"));
let contents: String = *parcel;   // the String moves out; parcel can't be used again
```

On a reference, `*` is the value it points at too, but you can only read it or borrow it: you can't move out of something you've been lent.

The first build has two errors, in this order:

- **E0599** "the method `clone` exists for struct `Box<Expr>`, but its trait bounds were not satisfied", at `left.clone()` in `undo`, with the help "consider annotating `Expr` with `#[derive(Clone)]`". Don't take it. It compiles, after one more error, and then `undo` copies the whole left side, node by node, into new boxes, and throws the original away.
- **E0507** "cannot move out of `expr` as enum variant `Add` which is behind a shared reference", at `match *expr` in `render`, with "data moved here" under `left` and `right`. Its help, "consider removing the dereference here", is sound.

Take the `.clone()` away and `undo` gets **E0308** "mismatched types", "expected `Expr`, found `Box<Expr>`", with the help "consider unboxing the value". That one is sound.

Copying isn't needed anywhere in this file, so leave `Expr` without `Clone`: one of the tests checks that `undo` moves the left side rather than copying it, by comparing where a number in it is in memory before and after.

<!-- stage: stretch2 -->
Add the next module to `lib.rs`:

```rust
pub mod stretch2;
```

In Spam filter, a `Vec<dyn Rule>` was E0277, "the size for values of type `(dyn Rule + 'static)` cannot be known at compilation time", because `dyn Rule` isn't `Sized`: it could be any type that implements `Rule`, so it has no one size. `str` and `[i64]` aren't `Sized` either. A `str` is some UTF-8 text of any length, and an `[i64]` is any number of `i64`s one after another. You've only ever used them behind a pointer, as `&str` and `&[String]`, and that pointer carries the length with it.

`src/stretch2.rs` has the calculator's memories, its paper tape and its screen:

```rust
pub struct Memory                                     // fields private: a name and a value
impl Memory {
    pub fn new(name: &str, value: i64) -> Memory
    pub fn name(&self) -> &str
    pub fn value(&self) -> i64
}

pub fn tape(calculations: &[Expr]) -> Box<[i64]>
pub fn on_screen<T: Display>(value: &T) -> String     // plus whatever T needs
```

- A memory's name never changes once it's given, so it doesn't need a `String`'s spare room to grow. The tests check that a `Memory` is two words for the name, a pointer and a length, plus the `i64`, and they drop the `String` a name was typed into before using the memory.
- `tape` prints the answer to each calculation that has one, in order, and nothing for those that don't. A tape doesn't grow once it's printed, so it's a `Box<[i64]>`: the slice's numbers, owned, on the heap.
- `on_screen` right-aligns anything printable on the twelve-character screen. The tests pass it numbers, text, and a `&dyn Display`: a trait object behind a plain reference instead of a box. One test names the type it's showing with a turbofish, as you did with `collect` and `parse`: `on_screen::<str>("Error")`, so `T` is `str` itself.

```rust
tape(&[Expr::sum(n(2), n(3)), Expr::quotient(n(1), n(0)), n(-1)])   // [5, -1]
on_screen(&1234)       // "        1234"
on_screen::<str>("Error")   // "       Error"
```

The first build has four errors, in this order:

- **E0277** "the size for values of type `str` cannot be known at compilation time", at `name: str`, with the note "only the last field of a struct may have a dynamically sized type" and two helps: "borrowed types always have a statically known size", for `&str`, and "the `Box` type always has a statically known size and allocates its contents in the heap", for `Box<str>`. Take the second. A `&str` field needs a lifetime and somebody else to own the text, and the tests drop it.
- **E0277** "the size for values of type `[i64]` cannot be known at compilation time", at `tape`'s return type, with the note "the return type of a function must have a statically known size".
- **E0277** "the trait bound `&str: Into<str>` is not satisfied" and **E0277** "the size for values of type `str` ...", both at `name.into()` in `new`. They go when the field's type is fixed; the line itself is right.

Once those are fixed, `tape`'s last line is **E0308** "mismatched types", "expected `Box<[i64]>`, found `Vec<i64>`". Its help, to call `Into::into`, is one right answer; `Vec` also has a method for exactly this, `into_boxed_slice`.

Then the library compiles and the tests don't: **E0277** "the size for values of type `str` cannot be known at compilation time" at `on_screen::<str>("Error")`, with the note "required by an implicit `Sized` bound in `on_screen`", and the same for `dyn std::fmt::Display`. A type parameter has a bound you didn't write, `Sized`, and `?Sized` takes it away. It only fits a parameter that is used behind a pointer. Here is one, which isn't `on_screen`:

```rust
fn same_place<T: ?Sized>(a: &T, b: &T) -> bool
```

<!-- stage: stretch3 -->
Add the last module to `lib.rs`:

```rust
pub mod stretch3;
```

`src/stretch3.rs` has a calculation that is known to have an answer:

```rust
pub struct Checked                                     // fields private: an Expr and its answer
impl Checked {
    pub fn new(expr: Expr) -> Result<Checked, CalcError>   // Err if the calculation has no answer
    pub fn answer(&self) -> i64
}

pub fn equals(checked: &Checked) -> String       // the screen after =: "(10 + 5) / 3 = 5"
pub fn has_working(checked: &Checked) -> bool    // false for a plain number
```

A `Checked` is an `Expr` with a promise attached: it has an answer, worked out once. Everything you can ask an `Expr`, you should be able to ask a `Checked`, and the tests do: they call `Expr`'s methods on one, lend one to `render`, which wants an `&Expr`, and read the `Expr` inside with `*`:

```rust
let checked = Checked::new(Expr::sum(n(2), n(3))).unwrap();
checked.eval()                   // Ok(5): Expr's method
render(&checked)                 // "2 + 3"
*checked == Expr::sum(n(2), n(3))   // true
```

The first build has two errors:

- **E0308** "mismatched types", "expected `&Expr`, found `&Checked`", at `render(checked)` in `equals`.
- **E0614** "type `Checked` cannot be dereferenced", at `**checked` in `has_working`. (`matches!(value, pattern)` is `true` when the value fits the pattern.)

Leave both lines alone. Using the field instead (`&checked.expr`) makes the library compile, and then the tests fail with **E0599** "no method named `eval` found for struct `Checked` in the current scope", the same E0308 at `render(&checked)`, and the same E0614. The tests can't see the field, and neither can anyone else outside the module. Methods on `Checked` that pass each call on to the `Expr` don't help either: they fix the first and not the other two.

Behind `*` is a trait, `std::ops::Deref`, as `+` was `Add` in Tape measure. Where `Add` had `type Output`, `Deref` has `type Target`: the type you get to when you look through the value.

```rust
use std::ops::Deref;

struct Sealed(Vec<u8>);    // not one of the exercises

impl Deref for Sealed {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        // a reference to what's inside
    }
}
```

With that impl, `*sealed` is the `[u8]`, `sealed.len()` finds the slice's method, and `&sealed` is accepted where a `&[u8]` is wanted. The compiler calls `deref` for you in all three.

There's a second trait, `DerefMut`, for changing the value through a `*` or a `&mut`. `Checked` mustn't have it: change its `Expr` and the answer it keeps would be wrong.
