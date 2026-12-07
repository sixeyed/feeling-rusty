Hollin Bridge station has a row of ticket barriers. Each one has a slot that takes a ticket, a screen, a gate that opens for one passenger and closes behind them, and a log of what it has done. The library behind them is yours to write, and by the end the compiler won't let anyone open a barrier that's already open.

<!-- stage: core -->
`src/lib.rs` has a `Ticket` and a `Barrier`:

```rust
#[derive(Debug, PartialEq)]
pub struct Ticket {                // no Clone: there's only one of each ticket
    pub number: u32,
    pub journey: String,
}
impl Ticket {
    pub fn new(number: u32, journey: &str) -> Ticket
}

pub struct Barrier {               // private fields:
    ticket: Option<Ticket>,        //   the ticket in the slot, if any
    message: String,               //   what the screen says
    log: Vec<String>,              //   what the barrier has done
}
impl Barrier {
    pub fn new() -> Barrier                     // empty slot, "Insert ticket", empty log
    pub fn ticket(&self) -> Option<&Ticket>
    pub fn message(&self) -> &str
    pub fn log(&self) -> &[String]
}
```

Write the five methods the starter stubs. Each one hands something owned out of a barrier it has only borrowed:

```rust
impl Barrier {
    pub fn insert(&mut self, ticket: Ticket) -> Option<Ticket>
    pub fn return_ticket(&mut self) -> Option<Ticket>
    pub fn show(&mut self, message: &str) -> String
    pub fn collect_log(&mut self) -> Vec<String>
    pub fn swap_logs(&mut self, other: &mut Barrier)
}
```

- `insert` puts the ticket in the slot and logs `ticket 1042 in`. If a ticket was already in the slot, it comes back out: that's the `Some`.
- `return_ticket` takes the ticket out of the slot and logs `ticket 1042 out`. With nothing in the slot it gives `None` and logs nothing.
- `show` puts a new message on the screen and hands back the old one.
- `collect_log` hands over the whole log and leaves the barrier an empty one, which fills up again from the next thing it does.
- `swap_logs` gives each barrier the other's log. The tickets stay where they are.

```rust
let mut barrier = Barrier::new();
barrier.insert(Ticket::new(1039, "Pennock to Hollin Bridge"))   // None
barrier.insert(Ticket::new(1042, "Hollin Bridge to Marram Sands"))   // Some(ticket 1039)
barrier.show("Seek assistance")   // "Insert ticket"
barrier.collect_log()             // ["ticket 1039 in", "ticket 1042 in"]
barrier.log()                     // []
```

The obvious first try is to hand the field back, `self.log`, and it fails with **E0507** "cannot move out of `self.log` which is behind a mutable reference". You were lent the barrier, and moving the log out would leave a hole in it: a `Barrier` with no log, which its owner would go on using. Pocket calculator met the same error behind a shared reference. A `&mut` lets you change what's there, but you still can't leave a hole.

Don't take the compiler's suggestions. For the log and the message it's "consider cloning the value if the performance cost is acceptable"; for the ticket, a note that "if `Ticket` implemented `Clone`, you could clone the value". A copy isn't what was asked for, and the tests check it isn't what you hand back: they note where the text of a journey, a message or a log is on the heap before the call and check that what comes back points at the same place. The other help, "consider borrowing here", gives you a reference, not the value.

What you can do is move a value out and put another one in its place in the same step, so there's never a hole. `std::mem` has three functions for that, each taking a `&mut`, so they work on a field behind `&mut self` as well as on a local. Here they are on things that aren't barriers:

```rust
use std::mem;

let mut tray = vec![3, 5];
let emptied = mem::take(&mut tray);                       // emptied is [3, 5]; tray is []

let mut label = String::from("Fragile");
let old = mem::replace(&mut label, String::from("This way up"));   // old is "Fragile"

let mut front = String::from("Coach A");
let mut back = String::from("Coach H");
mem::swap(&mut front, &mut back);                         // front is "Coach H", back "Coach A"
```

- `mem::take` leaves the type's default value behind, so it only works for a type that implements `Default`: an empty `Vec` or `String`, `0`, `None`.
- `mem::replace` puts in the value you give it and returns the old one.
- `mem::swap` exchanges two values of the same type.

None of them copies a `Vec`'s or a `String`'s contents. Those live on the heap; what moves is the small part in the struct: a pointer, a capacity and a length.

`Option` has two of these as its own methods: `option.take()` is `mem::take` for an `Option`, leaving `None`, and `option.replace(value)` puts in `Some(value)` and returns the old `Option`. They're the commonest of the lot.

This stage checks that `src/lib.rs` uses `std::mem` (it looks for `mem::`).

<!-- stage: stretch1 -->
When the gate opens for a passenger it must close again, whatever happens next: the passenger walks through, turns back, or the code that opened it returns early with an error. Remembering to call a `close` method on every path is how a gate gets left open. Instead, opening the barrier hands back a value, and when that value goes away, the gate closes.

You know a value is dropped when its owner goes out of scope, and that a `Box` or an `Rc` frees what it holds at that moment. You can run code of your own at that moment by implementing the `Drop` trait. Here it is on something that isn't a barrier:

```rust
struct Kettle {
    name: String,
}

impl Drop for Kettle {
    fn drop(&mut self) {
        println!("{} switched off", self.name);
    }
}
```

`drop` takes `&mut self` and is called for you: at the end of the block that owns the value, on an early `return`, or when you hand the value to `std::mem::drop`, which is in every file already as `drop(value)`. Using a value to look after something until it's dropped has a name, RAII ("resource acquisition is initialisation"), and the value is often called a guard.

Add a guard for an open barrier, and a second one for holding it open while someone wheels their bags through:

```rust
pub struct Passage<'a>     // private field: the barrier, borrowed with &'a mut
pub struct Hold<'a>        // private field: the barrier, borrowed with &'a mut

impl Barrier {
    pub fn open(&mut self) -> Passage<'_>    // logs "open"
}
impl Passage<'_> {
    pub fn hold(&mut self) -> Hold<'_>       // logs "held"
}
```

- Dropping a `Passage` logs `closed`.
- Dropping a `Hold` logs `released`.

```rust
{
    let mut passage = barrier.open();
    let _hold = passage.hold();
}
barrier.log()   // ["open", "held", "released", "closed"]
```

Two things happen at the closing brace. Locals are dropped in the reverse of the order they were declared in, so `_hold` goes first and `passage` second. And as each is dropped its `drop` runs. A test checks that order, and others check that the barrier closes on an early `return` and on `drop(passage)`. A `close` method you have to remember to call fails all of them.

Both guards hold a `&mut Barrier`, so each struct needs a lifetime parameter, as `Departure<'a>` did in Timetable. Leave it out and you get **E0106** "missing lifetime specifier", and its help is right again. The `'_` in `Passage<'_>` says the passage borrows from `self`. Without it, the method still compiles, with the warning "hiding a lifetime that's elided elsewhere is confusing". For the `Drop` impl, `impl Drop for Passage` is **E0726** "implicit elided lifetime not allowed here"; take its help, "indicate the anonymous lifetime". Nothing inside the impl needs the lifetime's name. `hold` returns `Hold<'_>`, borrowed from the passage: write `Hold<'a>` in an `impl<'a> Passage<'a>` and you get "lifetime may not live long enough", because the hold would outlive the borrow of the passage it came from.

Other errors on the way:

- **E0040** "explicit use of destructor method", if you call `passage.drop()`. Its help, "consider using `drop` function", is the way: `drop(passage)`.
- **E0499** "cannot borrow `barrier` as mutable more than once at a time", if you open a barrier while a passage on it is still alive. That's the borrow checker doing RAII's job: the passage has the barrier borrowed, so nothing else can touch it until the passage is gone. Reading the log then is **E0502** "cannot borrow `barrier` as immutable because it is also borrowed as mutable", for the same reason.
- **E0184** "the trait `Copy` cannot be implemented for this type; the type has a destructor": a type can't be both `Copy` and `Drop`.

`let _ = barrier.open();` drops the passage at once, because `_` doesn't keep the value. `let _passage = ...` keeps it to the end of the block.

<!-- stage: stretch2 -->
The gate in stretch 1 can't be left open by mistake. A barrier can still be told to do something that makes no sense in the state it's in, though: opened when it's already open, or closed when it's closed. You could keep a `bool` and check it at run time. This stage makes the wrong call fail to compile instead.

In Kitchen scales, `Grams` and `Millilitres` were different types, so the compiler caught a mix-up of the two. In Hire shop, `impl<T> Fleet<T> where T: Hire` gave methods to some fleets and not others. Put the two together, and a barrier's state becomes part of its type: `Barrier<Closed>` and `Barrier<Open>` are different types with different methods. This is called the typestate pattern.

Write it in a module of its own inside `src/lib.rs`, so its `Barrier` doesn't clash with core's:

```rust
pub mod gate {
    use crate::Ticket;

    // the types below go here
}
```

The tests reach it as `l5_ticket_barrier::gate::Barrier`.

```rust
pub struct Closed;                 // the states
pub struct Open;

pub struct Barrier<State>          // private fields: the log, and the state

impl Barrier<Closed> {
    pub fn new() -> Barrier<Closed>                         // an empty log
    pub fn open(self, ticket: &Ticket) -> Barrier<Open>     // logs "open for 1042"
}
impl Barrier<Open> {
    pub fn close(self) -> Barrier<Closed>                   // logs "closed"
}
impl<State> Barrier<State> {
    pub fn log(&self) -> &[String]
}
```

`Closed` and `Open` are marker types: `pub struct Closed;` is a struct with no fields, whose only value is written `Closed`. They hold nothing; they're only there to be named in `Barrier<Closed>`. Each state's methods are in an `impl` for that state alone, and the methods that work in any state are in the generic one.

`open` and `close` take `self`, not `&mut self`: the old barrier is used up and a new one, in the new state, comes back. Move the log across into it.

```rust
let ticket = Ticket::new(1042, "Hollin Bridge to Marram Sands");
let open: Barrier<Open> = Barrier::new().open(&ticket);
let closed: Barrier<Closed> = open.close();
closed.log()   // ["open for 1042", "closed"]
```

The first error comes as soon as you declare the struct with only a log in it: **E0392** "type parameter `State` is never used", with the help "consider removing `State`, referring to it in a field, or using a marker such as `PhantomData`". For now, take the middle one: give the struct a field `state: State`, and put `Closed` or `Open` in it when you build a barrier. The compiler then warns that "field `state` is never read". It's right, and stretch 3 is about that.

Now the wrong calls don't compile. Opening an open barrier is **E0599** "no method named `open` found for struct `l5_ticket_barrier::gate::Barrier<Open>` in the current scope", with the note "the method was found for `l5_ticket_barrier::gate::Barrier<Closed>`" (outside the crate, rustc writes the type's full path). Using a barrier after opening it is **E0382** "borrow of moved value: `closed`", with the note that `open` "takes ownership of the receiver `self`". A runtime check couldn't give you either before the code ran.

The tests name `Barrier<Closed>` and `Barrier<Open>` in their own functions, so each must be a type of its own. One of them also checks that a `Barrier<Open>` has no `open` method and a `Barrier<Closed>` no `close`: if you put `open` and `close` in the generic `impl` and check the state at run time, that test won't compile, with **E0369** "binary operation `==` cannot be applied to type `l5_ticket_barrier::gate::Barrier<Open>`".

A test can't contain code that doesn't compile, so the claim that opening twice doesn't compile goes in a doc test instead. A doc test marked `compile_fail` passes only if its code fails to compile. Here's one on something that isn't a barrier:

```rust
/// Platforms are numbered, not named:
///
/// ```compile_fail
/// let platform: u32 = "four";
/// ```
pub fn platform_count() -> u32
```

Put a `compile_fail` doc test on `open` that opens a barrier and then opens it again. A doc test is compiled as code outside your crate, so it needs `use l5_ticket_barrier::gate::Barrier;` and `use l5_ticket_barrier::Ticket;` at the top, as Weather station's examples needed their `use` lines. This stage runs `cargo test --doc`, which needs at least one doc test, and every doc test to pass.

`compile_fail` passes for any compile error at all, a typo or a missing `use` included. So write the block without `compile_fail` first, run `cargo test --doc`, and check that the error is the E0599 you expect. Then add the attribute. You can write the code after it, as `compile_fail,E0599`, and it documents what you meant, but on the stable toolchain rustdoc doesn't check it: only nightly does.

<!-- stage: stretch3 -->
The `state` field from stretch 2 is never read, and it doesn't need to be: everything the barrier knows about its state is in its type. This stage gets rid of it, and makes the states something no caller can build.

Make `Closed` and `Open` enums with no variants:

```rust
pub enum Closed {}
pub enum Open {}
```

An enum with no variants has no values at all. You can name the type, but nobody can make one, so they're only ever used as markers. Now the `state` field can't be filled in: `state: Closed` is **E0423** "cannot find value `Closed` in this scope", with the note "an enum named `Closed` exists in another namespace".

This is what the third suggestion in E0392's help was for. `std::marker::PhantomData<T>` is a type that holds nothing and takes no space, but tells the compiler the struct acts as if it held a `T`. Its only value is written `PhantomData`. Here it is in a struct that isn't a barrier:

```rust
use std::marker::PhantomData;

enum Celsius {}

struct Reading<Unit> {
    value: f64,
    unit: PhantomData<Unit>,
}

let reading: Reading<Celsius> = Reading { value: 21.5, unit: PhantomData };
```

Replace the `state` field with a `PhantomData<State>`. The tests check that a barrier, in either state, is exactly the size of its log, and that `Closed` and `Open` take no space.

A barrier's sign comes from its state. Add a trait that says what each state's sign is, and implement it for both:

```rust
pub trait BarrierState {
    fn sign() -> &'static str;      // "Insert ticket" for Closed, "Walk through" for Open
}

impl<State: BarrierState> Barrier<State> {
    pub fn log(&self) -> &[String]
    pub fn sign(&self) -> &'static str
}
```

`sign` takes no `self`, so it's called on the type, not on a value, which is just as well: there are no values of `Closed` or `Open`. Here's a call like it, on something that isn't a barrier:

```rust
trait Unit {
    fn symbol() -> &'static str;
}

fn label<U: Unit>(value: f64) -> String {
    format!("{value}{}", U::symbol())
}
```

Put the bound on the struct too, `pub struct Barrier<State: BarrierState>`, so that `Barrier<String>` isn't a type at all. Every generic `impl` then has to repeat the bound, and the one that doesn't is **E0277** "the trait bound `State: BarrierState` is not satisfied"; its help, "consider restricting type parameter `State` with trait `BarrierState`", is right.

```rust
let closed = Barrier::new();
closed.sign()           // "Insert ticket"
closed.open(&ticket).sign()   // "Walk through"
Open::sign()            // "Walk through"
```

This stage checks that `src/lib.rs` uses `PhantomData`.
