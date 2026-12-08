<!-- stage: core -->
The starter gave each member this:

```rust
set_list: Rc::new(SetList::clone(&self.set_list)),
```

`&self.set_list` is an `&Rc<SetList>`, and deref coercion turned it into the `&SetList` that `SetList::clone` wants, so every song was copied. `Rc::new` then put the copy in a new allocation with a count of its own. Every member had an `Rc`, and nobody was sharing. The fix is one word:

```rust
pub fn join(&self, name: &str, instrument: &str) -> Member {
    Member {
        name: name.to_string(),
        instrument: instrument.to_string(),
        set_list: Rc::clone(&self.set_list),
    }
}
```

`Rc::new(value)` makes one heap allocation holding the counts and the value, and an `Rc<T>` is a pointer to it. `Rc::clone` copies the pointer and adds 1 to the strong count; dropping an `Rc` takes 1 off. When the strong count reaches zero, the value is dropped. (There's a second count, for `Weak` pointers, which this challenge doesn't use.) Nobody owns the list more than anyone else: whichever handle goes last drops it, which is why the members still had it after the band was dropped.

The starter is the reason for writing `Rc::clone(&x)` rather than `x.clone()`. Here `SetList::clone` and `Rc::clone` differ by one word, and `x.clone()` could be either, depending on a type you can't see on the line. Written the long way, a reader knows nothing was copied. Clippy's `clone_on_ref_ptr` lint, off by default, enforces it.

A borrow would also share without copying: a `Member<'a>` holding `&'a SetList`, as Timetable's departures borrow their text. That works when one owner outlives every borrower, and it costs nothing at run time. Members join and leave whenever they like, and no scope outlives them all, so the count decides at run time when the last one has gone. In Shared tab one owner lent the tab for the length of a call; here several long-lived values each keep the list. When a borrow fits, prefer it.

`Rc` only gives shared access: there's no way to change the list through one yet.

<!-- stage: stretch1 -->
The list goes inside a `RefCell`, and the `RefCell` inside the `Rc`:

```rust
pub struct Member {
    name: String,
    instrument: String,
    set_list: Rc<RefCell<SetList>>,
}

// Band::new
set_list: Rc::new(RefCell::new(set_list)),

// Member
pub fn titles(&self) -> Vec<String> {
    self.set_list.borrow().songs().to_vec()
}

// stretch1.rs
pub fn add_song(&self, title: &str) {
    self.set_list.borrow_mut().add(title);
}
```

`Band`'s field and both `set_list` methods change the same way, `knows` borrows like `titles`, and `open_with` like `add_song`.

E0596 was the compiler keeping the borrowing rule. An `Rc` can't know whether another handle is reading the value, so it implements `Deref` and never `DerefMut`. `RefCell` moves the check to run time. Next to the value it keeps a counter of the borrows it has handed out. `borrow()` checks there's no writer and returns a `Ref<SetList>`, a guard that derefs to `&SetList`; `borrow_mut()` checks there's nobody at all and returns a `RefMut<SetList>`. Dropping the guard ends the borrow. Same rule, checked as the program runs, and a broken rule is a panic: stretch 2.

`titles` returning `Vec<String>` rather than `&[String]` was planned for this. The guard from `borrow()` is a temporary, dropped at the end of the statement, and a slice borrowed through it can't outlive it.

Two things that look like fixes aren't. Both need `&mut` to the `Rc`, which a method taking `&self` hasn't got, and neither shares a change. `Rc::make_mut` copies the value when there's another handle, which is core's bug again, and `Rc::get_mut` is `None` when there's another handle, so with a band it always is.

`Rc` can't free a cycle: two values holding `Rc`s to each other keep each other's count above zero forever. `Weak` is the tool for that, and a set list doesn't need it. `Rc`, `RefCell` and `Cell` are for one thread; Level 6 has the thread-safe pair, `Arc` and `Mutex`.

<!-- stage: stretch2 -->
In `suggest`, `set_list` held a `RefMut` from the first line to the last, so when `knows` asked for a shared borrow, the `RefCell` refused: "RefCell already mutably borrowed". In `encore`, `opener` was a `&String` into a live `Ref`, and `add_song` asked for a mutable borrow while it was there: "RefCell already borrowed". Both happened every time those lines ran. That isn't bad luck; it's the logic.

The fix is to make each borrow short:

```rust
pub fn suggest(&self, title: &str) -> bool {
    if self.knows(title) {
        return false;
    }
    self.add_song(title);
    true
}

pub fn encore(&self) -> Option<String> {
    let opener = self.set_list.borrow().songs().first()?.clone();
    self.add_song(&opener);
    Some(opener)
}
```

`knows` and `add_song` each borrow for one statement. In `encore`, the `Ref` is a temporary, dropped at the end of the `let`, and by then `opener` is a `String` of its own. Keeping the borrow and using it is fine too: `let mut set_list = self.set_list.borrow_mut();` followed by `set_list.contains(title)` and `set_list.add(title)` is one borrow doing both jobs. What doesn't work is holding one borrow and calling something that takes another.

A guard lives to the end of its scope, not to its last use, because it has a `Drop` impl that ends the borrow. A plain reference stops counting at its last use. So a guard in a variable at the top of a function holds the `RefCell` for the whole function; `drop(set_list)` or an inner block ends it sooner.

With plain references this is a compile error. With `&mut self` and a `&mut` borrow of a field still alive, calling `self.knows` is E0502, "cannot borrow `*self` as immutable because it is also borrowed as mutable". `RefCell` doesn't make the mistake legal, it only moves the check. `try_borrow_mut` returns `Err(BorrowMutError)` instead of panicking, but using it to step round the clash turns a loud bug into a quiet one: a duplicate check that says "not found", an encore that never lands.

<!-- stage: stretch3 -->
The field becomes a `Cell<u32>`, `join` starts it with `Cell::new(0)`, and the methods use `get` and `set`:

```rust
pub fn whats_next(&self, current: &str) -> Option<String> {
    self.looks.set(self.looks.get() + 1);
    let set_list = self.set_list.borrow();
    let songs = set_list.songs();
    let at = songs.iter().position(|song| song == current)?;
    songs.get(at + 1).cloned()
}

pub fn looks(&self) -> u32 {
    self.looks.get()
}
```

`whats_next` has to take `&self`: the tests call it through an `&Member` and an `Rc<Member>`, and neither gives out `&mut`. The count goes up first, so a question with no answer still counts.

`Cell` never hands out a reference to its contents through `&self`. `get` copies the value out, which is why it needs `T: Copy`, and `set` replaces it. With no reference to the inside, there's nothing to keep track of: no counter, no check, no panic, and a `Cell<u32>` is the size of a `u32`. For a type that isn't `Copy`, `replace` swaps in a new value and hands back the old one, and `take` leaves the default behind. `RefCell` does hand out references, `Ref` and `RefMut`, which is exactly why it needs its counter and its panics. A `RefCell<u32>` would pass the tests, which is why this stage checks for `Cell<u32>` by name. `Cell` is the right one for a number: smaller, and it can't fail.

Changing a field through `&self` isn't cheating the borrow rules. `whats_next` is a question, and it leaves the set list as it was; the count is bookkeeping beside it. That's *interior mutability*: changing a value through a shared reference (`&self`), because the type itself keeps the changes safe. `Cell` and `RefCell` are the standard library's two general tools for it on one thread. The standard library does it too. `Rc` keeps its counts in `Cell`s, which is how `Rc::clone`, taking `&self`, adds one.

Use it for counters and caches. A method that takes `&self` and changes what the value means to its callers is a surprise, and the signature was meant to warn them.
