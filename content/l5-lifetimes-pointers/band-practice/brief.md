A four-piece band rehearses from one set list. The library behind the band's app keeps the list in a `Band`, and every `Member` who joins is meant to read that same list. At the moment each member gets a copy, so the band ends up with five lists, and nobody would ever see anyone else's changes. The tests are right; the code is wrong.

<!-- stage: core -->
`src/lib.rs` has three types:

```rust
pub struct SetList                                   // fields private: the songs, in order
impl SetList {
    pub fn new(songs: &[&str]) -> SetList
    pub fn songs(&self) -> &[String]
    pub fn contains(&self, title: &str) -> bool
    pub fn add(&mut self, title: &str)               // to the end
    pub fn move_to_top(&mut self, title: &str) -> bool
}

pub struct Band                                      // fields private: the set list
impl Band {
    pub fn new(set_list: SetList) -> Band
    pub fn join(&self, name: &str, instrument: &str) -> Member
    pub fn set_list(&self) -> &Rc<SetList>
}

pub struct Member                                    // fields private: name, instrument, set list
impl Member {
    pub fn name(&self) -> &str
    pub fn instrument(&self) -> &str
    pub fn set_list(&self) -> &Rc<SetList>
    pub fn titles(&self) -> Vec<String>              // the songs, in order
    pub fn knows(&self, title: &str) -> bool
}
```

In Shared tab, a copy of the tab was the bug, and the fix was to lend the one tab with `&mut` for the length of a call: one owner was enough. Here it isn't. Each member is a value of its own that keeps the set list for as long as it lives, and no one of them is the owner. The tests even drop the `Band` and carry on using its members.

In Pocket calculator, a `Box` was a value's only owner. A `Box` has one owner; an `Rc` ("reference counted") has several. `Rc::new` puts a value on the heap with a count of 1, and `Rc::clone` hands out another `Rc` to the same value and adds 1 to the count. The value is dropped when the last `Rc` to it goes. Here it is on something that isn't a set list:

```rust
use std::rc::Rc;

let recipe = Rc::new(String::from("pancakes"));   // count 1
let on_the_fridge = Rc::clone(&recipe);            // the same String; count 2
Rc::strong_count(&recipe)                          // 2
Rc::ptr_eq(&recipe, &on_the_fridge)                // true: both point at the same value
```

`recipe.clone()` would do the same, but the convention is to write `Rc::clone(&recipe)`, so a reader can see that only the count goes up and nothing is copied. The walkthrough says why that matters here.

The starter already uses `Rc`, and every member has one. Run the tests: the songs are right, but `Rc::ptr_eq` says no two members read the same list, and the count never gets past 1. Find where a member's `Rc` comes from, and make it share the band's.

```rust
let band = Band::new(SetList::new(&["Tin Roof Rain", "Slow Ferry", "Copper Wire"]));
let ana = band.join("Ana", "vocals");
let ben = band.join("Ben", "bass");
Rc::ptr_eq(ana.set_list(), ben.set_list())   // true
Rc::strong_count(band.set_list())            // 3: the band, Ana and Ben
drop(band);
ana.titles()                                 // ["Tin Roof Rain", "Slow Ferry", "Copper Wire"]
```

Keep `set_list` returning an `&Rc`: the tests use it to compare and count. One test passes already.

<!-- stage: stretch1 -->
Members want to change the list: add a song, or pick a new opener. The code is in `src/stretch1.rs`, which isn't part of the library yet. Add this line to `src/lib.rs`:

```rust
pub mod stretch1;
```

The crate stops compiling, core tests included, until it's fixed. It adds two methods to `Member`:

```rust
pub fn add_song(&self, title: &str)                // to the end, for the whole band
pub fn open_with(&self, title: &str) -> bool       // false, and no change, if it isn't on the list
```

```rust
ana.add_song("Last Bus Home");
ben.titles()                     // ["Tin Roof Rain", "Slow Ferry", "Copper Wire", "Last Bus Home"]
cara.open_with("Copper Wire");   // true; everyone's list now starts with "Copper Wire"
```

The first build has two errors, one in each method:

- **E0596** "cannot borrow data in an `Rc` as mutable", with the help "trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<SetList>`".

`Rc` implements `Deref` (Pocket calculator's stretch 3) and not `DerefMut`: through an `Rc` you can only read. Other members hold the same list, so the compiler can't promise that nobody else is reading it.

`std::cell::RefCell` makes that promise at run time instead. It holds a value and lends it out: `borrow()` for reading, `borrow_mut()` for changing. It keeps count of the borrows it has handed out, and checks the same rule the compiler checks, many readers or one writer, each time you ask. Put it inside the `Rc`, and every handle can change the one value:

```rust
use std::cell::RefCell;

let scores = Rc::new(RefCell::new(vec![3, 1]));    // Rc<RefCell<Vec<i32>>>
let scoreboard = Rc::clone(&scores);
scores.borrow_mut().push(4);                       // a mutable borrow, for this statement
scoreboard.borrow().len()                          // 3
```

Changing a value through a shared reference, as `borrow_mut` does through `&self`, is called *interior mutability*.

Change the set list in `Band` and `Member` to an `Rc<RefCell<SetList>>`, and both `set_list` methods to return `&Rc<RefCell<SetList>>`: this stage's tests name that type. Keep the field names, `SetList`'s methods and `Band::new`'s signature. Core's tests keep passing, because all they do with the `Rc` is compare and count it.

Changing the two fields brings new errors in `lib.rs`:

- **E0308** "mismatched types", "expected `RefCell<SetList>`, found `SetList`", in `Band::new`. Its help, `.into()`, works; `RefCell::new` says what it does.
- **E0308** "mismatched types", "expected `&Rc<SetList>`, found `&Rc<RefCell<SetList>>`", in each `set_list`.
- **E0599** "no method named `songs` found for struct `Rc<RefCell<SetList>>` in the current scope", and the same for `contains`, `add` and `move_to_top`. A method call looks through the `Rc` but not through the `RefCell`: you have to ask it for a borrow.

A `Band` that owns the `SetList` and lends it with `&mut` won't do: the tests hold several members at once, and each one changes the list through `&self`.

<!-- stage: stretch2 -->
Add the next module to `lib.rs`:

```rust
pub mod stretch2;
```

It compiles. It adds two more methods to `Member`, built on the ones you've fixed:

```rust
pub fn suggest(&self, title: &str) -> bool     // adds title unless it's on the list; whether it was added
pub fn encore(&self) -> Option<String>         // adds the opener to the end again; None for an empty list
```

```rust
ben.suggest("Last Bus Home")   // true; it's on everyone's list
ana.suggest("Slow Ferry")      // false: it's on the list already
ana.encore()                   // Some("Tin Roof Rain"), now first and last
```

Run the tests, and four of them panic, every time:

- "RefCell already mutably borrowed", from `suggest`, at the `borrow()` in `knows`.
- "RefCell already borrowed", from `encore`, at the `borrow_mut()` in `add_song`.

That's the rule from stretch 1, broken at run time: something asked for a borrow while a borrow that doesn't allow it was still alive. The line in the message is the borrow that was refused. `knows` and `add_song` are right; the borrow that's still alive is in the function that called them, in `src/stretch2.rs`. Fix it there. The app's runner shows only the panic message. To see the whole chain of calls in a terminal, run `RUST_BACKTRACE=1 cargo test --test stretch2`: under the `borrow` it lists `Member::knows`, and under that `Member::suggest`, the method that called it.

A borrow from a `RefCell` lasts as long as the value `borrow` or `borrow_mut` handed back. Kept in a variable, that's to the end of the block; used in one expression and not kept, it's to the end of the statement. Make each borrow end before the next one starts.

`try_borrow` and `try_borrow_mut` are the forms that return a `Result` instead of panicking. They're for code that has something sensible to do when the value is busy, and here they'd only hide the bug: the tests check that a duplicate is refused and that the encore lands.

When this stage is fixed its tests pass; none of them expects a panic.

<!-- stage: stretch3 -->
The band leader wants to know who keeps asking what comes next. `src/stretch3.rs` has two more methods; add it to `lib.rs`:

```rust
pub mod stretch3;
```

The author wrote the methods and never added the field they use. Until there is one, the build fails with **E0615** "attempted to take value of method `looks` on type `&mut Member`", and the same for `&Member`: the only `looks` so far is the method. One help says "use parentheses to call the method"; don't take it, or `looks` calls itself forever. Add a field `looks` to `Member`, as a `u32`, the type the author had in mind, and start it at 0 in `join`.

Then the library compiles and the tests don't. The methods they call:

```rust
pub fn whats_next(&self, current: &str) -> Option<String>   // the song after current; counts a look
pub fn looks(&self) -> u32                                  // how many times this member has asked
```

```rust
ben.whats_next("Tin Roof Rain")   // Some("Slow Ferry")
ben.whats_next("Copper Wire")     // None: it's the last song
ben.looks()                       // 2: a question with no answer still counts
```

The starter's `whats_next` takes `&mut self`, and the tests ask through a shared reference and through an `Rc<Member>`, so there are three kinds of **E0596**: "cannot borrow `*member` as mutable, as it is behind a `&` reference", "cannot borrow `ana` as mutable, as it is not declared as mutable", and "cannot borrow data in an `Rc` as mutable". Asking what comes next doesn't change the band's list, so `whats_next` takes `&self`. Change that and the next error is **E0594** "cannot assign to `self.looks`, which is behind a `&` reference", whose help puts the `&mut self` back.

For a value that's `Copy`, `std::cell` has a simpler tool than `RefCell`, and this stage is about it: `Cell`. A `Cell` never lends out its contents. `get` copies the value out and `set` puts a new one in:

```rust
use std::cell::Cell;

let lap = Cell::new(1u8);
lap.set(7);
lap.get()    // 7
```

Make `looks` a `Cell<u32>` in `src/lib.rs`; the tests can't tell it from a `RefCell<u32>`, so the stage checks for it. On the way, `self.looks += 1` is **E0368** "binary assignment operation `+=` cannot be applied to type `Cell<u32>`", and returning `self.looks` from `looks` is **E0308** "mismatched types", "expected `u32`, found `Cell<u32>`".
