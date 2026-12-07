<!-- stage: core -->
Each method takes something out of a barrier it has only borrowed, and puts something back in the same step:

```rust
use std::mem;

impl Barrier {
    pub fn insert(&mut self, ticket: Ticket) -> Option<Ticket> {
        self.log.push(format!("ticket {} in", ticket.number));
        self.ticket.replace(ticket)
    }

    pub fn return_ticket(&mut self) -> Option<Ticket> {
        let ticket = self.ticket.take()?;
        self.log.push(format!("ticket {} out", ticket.number));
        Some(ticket)
    }

    pub fn show(&mut self, message: &str) -> String {
        mem::replace(&mut self.message, message.to_string())
    }

    pub fn collect_log(&mut self) -> Vec<String> {
        mem::take(&mut self.log)
    }

    pub fn swap_logs(&mut self, other: &mut Barrier) {
        mem::swap(&mut self.log, &mut other.log);
    }
}
```

E0507 isn't about who owns the barrier; it's about what the owner would find afterwards. A move out of a field leaves the field holding nothing valid, and the owner, who only lent you the barrier, would carry on using it. The `std::mem` functions never leave a gap: the field holds a valid value before the call and after it.

Which one to use depends on what should be left behind. The log should be empty, which is `Vec`'s default, so `take`. The screen should show the new message, not an empty string, so `replace`. Two logs each get the other's, so `swap`. The slot is an `Option`, and `Option::take` and `Option::replace` are those two functions made into methods. `mem::replace(&mut self.ticket, Some(ticket))` works just as well, and clippy suggests `replace` instead.

None of this copies text. A `Vec<String>` in a struct is three words: where its buffer is, how big the buffer is, and how much of it is used. `take` moves those three words out and writes an empty `Vec`'s three words in. The buffer itself doesn't move, which is why the tests can check its address. A `clone` would build a second buffer, string by string, and the first would be thrown away.

In `insert`, the number is read before `replace` moves the ticket into the slot; afterwards it's E0382, "borrow of moved value: `ticket`". `?` on an `Option` returns `None` early, as it did in Timetable.

<!-- stage: stretch1 -->
Each guard holds the barrier borrowed, and writes its line when it goes:

```rust
impl Barrier {
    pub fn open(&mut self) -> Passage<'_> {
        self.log.push(String::from("open"));
        Passage { barrier: self }
    }
}

pub struct Passage<'a> {
    barrier: &'a mut Barrier,
}

impl Passage<'_> {
    pub fn hold(&mut self) -> Hold<'_> {
        self.barrier.log.push(String::from("held"));
        Hold {
            barrier: self.barrier,
        }
    }
}

impl Drop for Passage<'_> {
    fn drop(&mut self) {
        self.barrier.log.push(String::from("closed"));
    }
}

pub struct Hold<'a> {
    barrier: &'a mut Barrier,
}

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        self.barrier.log.push(String::from("released"));
    }
}
```

The compiler inserts the call to `drop` wherever a value's owner stops owning it: at a closing brace, on every `return`, at a `?` that leaves early, and inside `std::mem::drop`, which takes the value by value and does nothing with it. That's why the early-return test passes without any code on that path. It also runs when a panic unwinds the stack. It doesn't run for a value that's never dropped: `std::mem::forget` exists to do that on purpose.

`drop` takes `&mut self` rather than `self`, because the value's fields still have to be dropped after it, one by one, in the order they're declared. That's also why you can't call `drop` yourself (E0040): the value would be dropped twice.

In `hold`, `self.barrier` is a `&'a mut Barrier` behind a `&mut self`, and a `&mut` can't be copied. Putting it straight into a field whose type is known makes the compiler reborrow it, `&mut *self.barrier`, for as long as the `&mut self` lasts, which is what `Hold<'_>` says. Moving it into a local first is E0507: moving it out would leave the passage without its barrier.

The borrow is what makes this RAII and not a convention. While a `Passage` is alive, the barrier is mutably borrowed, so nothing else can open it or look at it, and when the passage goes, the gate is closed and the borrow ends together.

<!-- stage: stretch2 -->
The state is a type parameter, and each state gets its own `impl`:

```rust
pub mod gate {
    use crate::Ticket;

    pub struct Closed;
    pub struct Open;

    pub struct Barrier<State> {
        log: Vec<String>,
        state: State,
    }

    impl Barrier<Closed> {
        pub fn new() -> Barrier<Closed> {
            Barrier {
                log: Vec::new(),
                state: Closed,
            }
        }

        /// Opens the barrier for a ticket. Only a closed barrier can be
        /// opened, so opening one twice doesn't compile:
        ///
        /// ```compile_fail,E0599
        /// use l5_ticket_barrier::gate::Barrier;
        /// use l5_ticket_barrier::Ticket;
        ///
        /// let ticket = Ticket::new(1042, "Hollin Bridge to Marram Sands");
        /// let open = Barrier::new().open(&ticket);
        /// open.open(&ticket);
        /// ```
        pub fn open(self, ticket: &Ticket) -> Barrier<Open> {
            let mut log = self.log;
            log.push(format!("open for {}", ticket.number));
            Barrier { log, state: Open }
        }
    }

    impl Barrier<Open> {
        pub fn close(self) -> Barrier<Closed> {
            let mut log = self.log;
            log.push(String::from("closed"));
            Barrier { log, state: Closed }
        }
    }

    impl<State> Barrier<State> {
        pub fn log(&self) -> &[String] {
            &self.log
        }
    }
}
```

`impl Barrier<Closed>` is Hire shop's `impl<T: Hire> Fleet<T>` taken as far as it goes: instead of "every `T` with this trait", it's exactly one type. A `Barrier<Open>` has no `open`, so calling it is an error at compile time, in the caller's code, before anything runs. A `bool` and a check would find the same mistake only on the path that runs it.

`open` takes `self`, so the closed barrier is gone once it's opened. Moving the log out of `self` here is fine, unlike in core: the method owns `self`, and nobody will look at it again. The `Vec` moves, its contents don't, and the new barrier is the old log with a different type around it.

The doc test is the only place the "doesn't compile" claim can live, and `compile_fail` is a weak check: any error passes it. Seeing E0599 once without the attribute is what makes it mean something. On nightly, `compile_fail,E0599` would fail if the error were a different one.

Clippy asks for `impl Default for Barrier<Closed>` beside a `new` with no arguments; it isn't needed for the tests.

<!-- stage: stretch3 -->
The state lives only in the type, and the trait gives each state its sign:

```rust
pub mod gate {
    use std::marker::PhantomData;

    use crate::Ticket;

    pub trait BarrierState {
        fn sign() -> &'static str;
    }

    pub enum Closed {}
    pub enum Open {}

    impl BarrierState for Closed {
        fn sign() -> &'static str {
            "Insert ticket"
        }
    }

    impl BarrierState for Open {
        fn sign() -> &'static str {
            "Walk through"
        }
    }

    pub struct Barrier<State: BarrierState> {
        log: Vec<String>,
        state: PhantomData<State>,
    }

    // new, open and close as before, with `state: PhantomData`

    impl<State: BarrierState> Barrier<State> {
        pub fn log(&self) -> &[String] {
            &self.log
        }

        pub fn sign(&self) -> &'static str {
            State::sign()
        }
    }
}
```

The compiler refuses an unused type parameter for a reason. It works out some things about a generic type from its fields: whether it can be sent to another thread, how its lifetimes may be stretched or shrunk, and what dropping it might drop. With no field mentioning `State`, it has nothing to go on. `PhantomData<State>` answers "treat this as if it held a `State`", and costs nothing: it's a zero-sized type, so a `Barrier<Open>` is the same size as a `Vec<String>`, and the state disappears entirely from the compiled program.

A unit struct takes no space either, so stretch 2's `state: State` was free too. What it needed was a value, and with empty enums there isn't one to give. That's a good property for markers: nobody can build an `Open` and pass it around as if it meant something.

`State::sign()` calls the trait's function on the type parameter. There's no `self` involved: in the compiled `Barrier<Open>::sign`, it's just `"Walk through"`.

The bound on the struct stops `Barrier<String>` existing at all. It doesn't stop a caller writing `impl BarrierState for` a state of their own. To close that off, libraries "seal" the trait: give it a supertrait, as Museum labels gave `Label` the supertrait `Display`, but one in a private module that nobody outside the crate can name, so nobody else can implement it.
