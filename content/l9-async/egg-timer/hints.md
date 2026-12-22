<!-- stage: core -->
A countdown has to remember something from one poll to the next. What is it, and which of the two answers does each poll give, depending on it?

---

`Poll::Pending` and `Poll::Ready(())` are the two answers. `cx.waker()` borrows the waker for this poll, and `wake_by_ref()` wakes it without using it up. Changing a field through `Pin<&mut Self>` needs `mut self` in the signature, and works because `Countdown` is `Unpin`.

---

The work is in `poll`, with one field behind it that `new` sets and `remaining` reads. The brief's last rule is the one to get right there: of `poll`'s two answers, only one has to arrange the next poll, and it has to do that before it answers.

<!-- stage: stretch1 -->
The timer and its ringer are two values that may end up on two threads, and they need to agree on two things: whether the timer has rung, and who to wake when it does.

---

An `Arc<Mutex<..>>` of a small struct, with a `bool` and an `Option<Waker>`, shared by both halves. `cx.waker().clone()` keeps a waker beyond the poll, `Option::take` lifts it out for the ringer, and `Waker::will_wake` tells you whether a new clone is needed. `std::thread::spawn` and `std::thread::sleep` make `start`.

---

The shared struct sits behind both `EggTimer` and `Ringer`. The care goes in `EggTimer::poll`: what it reads and what it keeps happen under one lock, and what it keeps is from this poll, never an older one; `Ringer::ring` works the same state from the other side. `start` needs nothing new: it's built on `new`.

<!-- stage: stretch2 -->
`Timed` is ready exactly when the future inside it is. So its `poll` is mostly the inner future's `poll`, with one number to keep up to date on the way through.

---

`Pin::new` on a `&mut` to the inner future gives a `Pin<&mut F>`, because `F: Unpin`, and `self.polls` can be changed because `Timed<F>` is `Unpin` too. `Poll::map` turns a `Poll<T>` into a `Poll<U>`, leaving `Pending` as it is. `Box::pin` makes a `Pin<Box<F>>`.

---

The work is in the `Future` impl's `poll`. Think about where the count goes up, so that the poll that finishes is counted too, and hand the inner future the very `Context` you were given. `timed` builds on `Timed::new`.

<!-- stage: stretch3 -->
An executor has two things to do: poll, and wait until polling is worth doing again. Which thread is waiting, and how does a waker that's woken on a different thread reach it?

---

`std::task::Wake` on a struct that holds a `std::thread::Thread`, made into a waker with `Waker::from` and an `Arc`, as the brief's doorbell is. `thread::current()` is the thread to wake, `Thread::unpark` wakes it, and `thread::park` is the wait. `std::pin::pin!` pins the future on the stack, and `Pin::as_mut` lends it to each poll.

---

`thread_waker` is a few lines around your `Wake` type. In `block_on`, the waker and the `Context` belong outside the loop. Inside it, think about which step can leave the loop, and where the park goes so the thread never sleeps on a future that has just said it's ready.
