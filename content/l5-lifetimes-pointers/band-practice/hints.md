<!-- stage: core -->
Every member has an `Rc`, and every count is 1. If three handles pointed at one list, what would the count be? So how many lists are there after three members join, and which line makes them?

---

`Rc::new` always starts a new value on the heap with a count of its own, 1. `Rc::clone` makes another handle on a value that's already there, and adds 1 to its count. Calling `clone` on the `SetList` itself copies every song.

---

The fix is in `Band::join`, in the value it gives the new member's `set_list` field. At the moment it copies the band's list and wraps the copy in a brand-new `Rc`; make it a new handle on the band's own `Rc` instead, written the conventional way. Nothing else in the file needs to change.

<!-- stage: stretch1 -->
Three members hold the same list. If one of them could change it through their `Rc`, what would the others' reads see halfway through? The compiler can't count the handles, so it refuses every one. What would have to keep count instead?

---

`RefCell<T>` keeps count of its borrows at run time: `borrow()` gives shared access, `borrow_mut()` gives mutable access, and a broken rule is a panic. It goes inside the `Rc`, so every handle reaches the same `RefCell`. Method calls look through an `Rc`, but not through a `RefCell`.

---

In `lib.rs`, the type changes in four places: the two fields and the two `set_list` return types; then `Band::new` puts the list in a `RefCell` before the `Rc`. After that, every method that touches the list, in `lib.rs` and in `stretch1.rs`, asks the `RefCell` for a borrow first: a shared one to read, a mutable one to change.

<!-- stage: stretch2 -->
The panic points at the borrow that was refused, in `knows` or `add_song`. Which function called that one, and what was it still holding when it made the call?

---

A borrow from a `RefCell` lasts as long as the guard value that `borrow` or `borrow_mut` returned: to the end of the block if it's stored in a variable, to the end of the statement if it isn't. Plain references would have been rejected at compile time for the same thing.

---

Both fixes are in `stretch2.rs`. In `suggest`, the mutable borrow taken on the first line is still held when the check runs: either it starts later, or it does the checking itself. In `encore`, the opener is a reference into a borrow that's still alive when `add_song` runs; get an owned copy of the title, so that borrow has ended before the call.

<!-- stage: stretch3 -->
The tests call `whats_next` through `&Member` and through an `Rc<Member>`. Neither can give out `&mut`. So what receiver must it have, and how can a method with that receiver change a number?

---

That's interior mutability, and for a `Copy` value the tool is `Cell`: `get` copies the value out and `set` stores a new one. It never lends out a reference to what's inside, so there's no borrow to keep count of, and it can't panic.

---

Three places: the type of the `looks` field and its starting value in `Band::join`; the receiver of `whats_next`; and the two lines in `stretch3.rs` that use `looks`, which go through the `Cell`'s methods instead of reading and assigning the field.
