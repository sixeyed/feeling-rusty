<!-- stage: core -->
Every field that holds an `Expr` becomes a `Box<Expr>`, and the constructors box their arguments:

```rust
pub enum Expr {
    Number(i64),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

pub fn sum(left: Expr, right: Expr) -> Expr {
    Expr::Add(Box::new(left), Box::new(right))
}
// difference, product and quotient the same way
```

An enum value is stored in one block of memory, big enough for its largest variant plus a tag saying which variant it is. The compiler works that size out when the program is compiled. With `Add(Expr, Expr)`, an `Expr` has to be big enough to hold two `Expr`s, each big enough to hold two more, with no end, so there's no size that works. That's E0072.

A `Box<Expr>` is a pointer, one machine word, because `Expr` is a sized type. Now the largest variant is two pointers, and an `Expr` is 24 bytes on a 64-bit machine, for `2 + 3` or for a calculation a thousand operations long. The rest of the tree is on the heap, one allocation per box. That's why the compiler's suggestion was the right one: any pointer breaks the cycle, and `Box` is the one that owns what it points at, as an `Expr` should own its operands. A `&Expr` field would need a lifetime and an owner somewhere else.

`Box::new(left)` moves `left` into a new heap allocation. After that, moving the box moves only the pointer, never the value behind it, so building a bigger calculation out of smaller ones never copies the smaller ones again. The box is the value's only owner. When it's dropped, the `Expr` inside is dropped and then its memory is freed, so dropping a calculation frees every box in its tree.

A `Vec<Expr>` of operands would have broken the cycle too, since a `Vec` is also a fixed-size value pointing at the heap. It would also let an `Add` have three operands, or none. Two boxes say exactly two.

`eval` didn't change, even though `left` is now a `&Box<Expr>` and `eval` is a method of `Expr`. Method calls look through the box to find it; stretch 3 shows how.

<!-- stage: stretch1 -->
`render` matches on the reference it was lent, and `undo` moves the left side out of the box it owns:

```rust
pub fn render(expr: &Expr) -> String {
    match expr {
        Expr::Number(n) => n.to_string(),
        Expr::Add(left, right) => format!("{} + {}", operand(left), operand(right)),
        // Sub, Mul and Div the same, with their own signs
    }
}

pub fn undo(expr: Expr) -> Expr {
    match expr {
        Expr::Number(n) => Expr::Number(n),
        Expr::Add(left, _) | Expr::Sub(left, _) | Expr::Mul(left, _) | Expr::Div(left, _) => *left,
    }
}
```

In `render`, `*expr` is the `Expr` that was lent, and a pattern like `Expr::Add(left, right)` binds by value, so it tried to move the two boxes out of something borrowed: E0507. Matching on `expr` itself, a reference, binds each field as a reference instead, so `left` is a `&Box<Expr>`. Writing `Expr::Add(ref left, ref right)` and keeping the `*` does the same. `operand` wants a `&Expr`, and `operand(left)` and the starter's `operand(&left)` both compile: the compiler looks through the references and the box to find it. That's stretch 3.

`undo` owns `expr`, so the match moves the boxes out of it, and `left` is a `Box<Expr>` that belongs to `undo`. `*left` moves the `Expr` out of the box, which is then freed. The `Expr` moves to the caller as the return value. The right side's box is dropped at the end of the arm, and its whole subtree with it. `Box` is the only pointer you can move out of with `*` like this; through a `&` or any other type, `*` lets you read and borrow, not move.

`#[derive(Clone)]` with `*left.clone()` passes every test. It copies the whole left side, a new allocation for each box in it, and then drops the original along with the right side. That's what the test that compares addresses catches: the 2 it checks ends up in a new box. The help fixed the error it was looking at, which was "this can't be copied", not the question of whether a copy was needed, the same thing Waiting list found.

A pattern can't look inside a box. `Expr::Add(Expr::Number(a), _)` is E0308, "expected `Box<Expr>`, found `Expr`", because the field is a box. Match on the value inside instead: `match **left` when you've been lent the box, `match *left` when you own it.

<!-- stage: stretch2 -->
The name becomes a `Box<str>`, the tape a `Box<[i64]>`, and `on_screen` gives up the `Sized` bound:

```rust
pub struct Memory {
    name: Box<str>,
    value: i64,
}

pub fn tape(calculations: &[Expr]) -> Box<[i64]> {
    // the loop that fills `printed` is unchanged
    printed.into_boxed_slice()
}

pub fn on_screen<T: Display + ?Sized>(value: &T) -> String {
    format!("{value:>12}")
}
```

To keep a value in a variable or a field, pass it or return it, the compiler has to know its size when the program is compiled. `str`, `[i64]` and `dyn Display` have no one size: some text, some number of `i64`s, some type that can be displayed. They're *dynamically sized types*, and they only appear behind a pointer. That pointer is *wide*: two words instead of one, unlike core's boxes. `&str`, `&[i64]`, `Box<str>` and `Box<[i64]>` are a pointer and a length. `&dyn Display` and `Box<dyn Rule>` are a pointer and a pointer to the vtable. A `Box<T>` of a sized `T` is one word. That's what Spam filter's box was for: `Vec<dyn Rule>` had no item size, and every `Box<dyn Rule>` is two words, whichever rule is inside.

A `String` is a pointer, a length and a capacity; a `Box<str>` is the same text without the capacity, so it can't grow, and it's one word smaller. `name.into()` copies the text into a heap allocation exactly its length. `into_boxed_slice` drops a `Vec`'s spare capacity, which can mean moving the numbers to a smaller allocation. Most code keeps `String` and `Vec`; a boxed `str` or slice is for values that are finished, like a name or a printed tape.

Every type parameter has the bound `Sized` unless you say otherwise, because most generic code keeps `T`s in variables. `on_screen` only ever touches its `T` through `&T`, so it can do without: `?Sized` means "maybe sized", and it's the only bound written with a `?`. With `T` as `str`, `value` is a wide `&str`.

Taking `&str` loses the numbers, and `&dyn Display` loses the text: a `&str` can't become a `&dyn Display`, because `str` is already unsized, and only a sized type can be turned into a `dyn Display`. That second one is E0277 for `str` again.

<!-- stage: stretch3 -->
One impl, and the two functions compile as they were:

```rust
use std::ops::Deref;

impl Deref for Checked {
    type Target = Expr;

    fn deref(&self) -> &Expr {
        &self.expr
    }
}
```

`deref` lends out the `Expr`, and the compiler calls it for you in three ways.

- `*checked`, on a `Checked`, becomes `*Deref::deref(&checked)`: the `Expr`, which you can read or borrow. You can't move it out: `let e: Expr = *checked;` is E0507, "cannot move out of dereference of `Checked`". Only `Box` allows that.
- In a method call, the compiler tries the value, then a reference to it, then looks through it with `deref` and tries again, as many times as it takes. `checked.eval()` finds `Expr::eval` one step in. In core, `left.eval()` went from `&Box<Expr>` through `Box<Expr>` to `Expr`.
- *Deref coercion*: where a reference is expected to be of one type, as a function's argument, and it's a reference to another, the compiler adds as many `deref`s as it takes to make it fit. `render(&checked)` turns `&Checked` into `&Expr`.

That last one has been happening since Level 2. `String` implements `Deref<Target = str>`, which is why every `&String` was accepted where a `&str` was wanted, and `Vec<T>` implements `Deref<Target = [T]>`, which is why `&Vec<String>` went where `&[String]` did. `Box<T>` implements `Deref<Target = T>`, which is why stretch 1's `operand(left)` turned a `&Box<Expr>` into a `&Expr`.

`Deref` doesn't make `Checked` a kind of `Expr`. A function that takes an `Expr` by value, or a `&Vec<Expr>`, won't take a `Checked`, and a generic function's bounds see `Checked`'s own traits, not `Expr`'s. The convention is to implement `Deref` for smart pointers, types like `Box`, `String` and `Vec` whose job is to own and give access to one value. `Checked` fits, as `String` fits over `str`: it is its `Expr`, plus a promise. What `Deref` isn't for is a struct that has a field and wants that field's methods, a `Car` that derefs to its `Engine`: that's faking inheritance, and it confuses readers.

`DerefMut` is the other half, `fn deref_mut(&mut self) -> &mut Self::Target`, for `*x = ...` and `&mut` coercion. `Box`, `String` and `Vec` have it. `Checked` doesn't, so its answer stays right.
