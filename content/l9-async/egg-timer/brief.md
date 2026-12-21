Hollins Farm does bed and breakfast, and every guest's egg is boiled to order: four minutes for soft, six for medium, nine for hard. The kitchen's timers run on a little crate of their own, and this time there's no tokio in it. For six challenges you've written `.await` and let tokio do the rest. Over four stages you'll write the rest yourself: a future by hand, a timer that another thread finishes, a future that wraps another and counts how often it was polled, and last an executor of your own that runs them all.

**The crate.** `Cargo.toml` has no dependencies, and that's the point: everything here is in `std`. tokio is only a dev-dependency, so the tests can show your futures working on a real runtime in the first three stages; `src/` can't use it. `src/lib.rs` starts with `#![forbid(unsafe_code)]`, and none of the stages needs `unsafe`. The starter has the core's `Countdown` in `src/countdown.rs`; each later stage's types are yours to write, in a module of your own brought out in `src/lib.rs` with `pub use`, as `Countdown` is. The tests import everything from the crate's root. The crate is edition 2021, where `Future` isn't in the prelude: a module that names it needs `use std::future::Future;`, or it's **E0405** "cannot find trait `Future` in this scope".

**The tests.** Most of them poll your futures by hand, as a runtime would, with two helpers from `tests/common/mod.rs`. `WakeCounter::new()` makes a counter, `counter.waker()` a `Waker` that adds one to it each time it's woken, and `counter.wakes()` reads the count. `poll_once(&mut future, &waker)` polls a future once, with that waker in the `Context`, and gives back the `Poll`. Where something should be woken from another thread, a test waits for it for five seconds at most and then fails with "still waiting after 5 seconds for ...", saying what it was waiting for; a correct answer takes a few milliseconds.

<!-- stage: core -->
**What `.await` does.** A future is any type that implements `std::future::Future`, which has one method:

```rust
pub trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

Whoever runs the future calls `poll`. It gives back `Poll::Ready(output)` once the future has finished, or `Poll::Pending` if it hasn't yet, and then it's polled again later. `.await` in an `async fn` is that call: if the future inside says `Pending`, the whole `async fn` says `Pending` to whoever polled it, all the way up to the runtime.

*Later* is the hard part. A runtime doesn't poll a pending future again and again in a loop; it waits until the future asks to be polled. The `Context` carries a `Waker`, from `cx.waker()`, and waking it, with `wake_by_ref()` or with `wake()` on a clone, tells the runtime that this task should be polled again. So a future that returns `Pending` must first make sure that something will wake the waker when it's worth polling again. If nothing ever does, the task is never polled again, and it waits for ever.

`Pin<&mut Self>` is a pointer to the future that promises it won't be moved; stretch 2 explains why that matters. For a type whose fields are plain numbers, it works like `&mut Self`, as long as you write `mut self` in the signature when you change a field: without the `mut` it's **E0596** "cannot borrow `self` as mutable, as it is not declared as mutable". Here's a future that is ready at once, on its first poll:

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct Toast {
    slices: u32,
}

impl Future for Toast {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> {
        Poll::Ready(self.slices)
    }
}
```

`Countdown` is in the starter, in `src/countdown.rs`, with `todo!` bodies. Fill it in:

```rust
pub struct Countdown { /* fields are yours to choose */ }

impl Countdown {
    pub fn new(ticks: u32) -> Countdown
    pub fn remaining(&self) -> u32
}

impl Future for Countdown {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()>
}
```

- A countdown ticks once each time it's polled. `Countdown::new(3)` gives `Pending` on its first three polls, and `Ready(())` on the fourth. `Countdown::new(0)` is ready on its first poll.
- `remaining` is the number of ticks still to go: 3 for a new `Countdown::new(3)`, 0 once it has ticked three times.
- Each poll that gives `Pending` wakes the waker in that poll's `Context` once, before it returns. A poll that gives `Ready` wakes nothing. Nothing else is going to wake a countdown, so it has to ask for its own next poll.

```rust
let counter = WakeCounter::new();
let mut countdown = Countdown::new(1);
assert_eq!(poll_once(&mut countdown, &counter.waker()), Poll::Pending);
assert_eq!(counter.wakes(), 1);
assert_eq!(poll_once(&mut countdown, &counter.waker()), Poll::Ready(()));
```

Two of the tests also await countdowns on tokio, on the paused clock, one of them two at once with `join!`. A countdown that returns `Pending` without waking anyone is never polled again there, so those tests fail with "still waiting after an hour for ...".

On the starter, every test fails with a message such as "not yet implemented: make a countdown of 3 ticks".

<!-- stage: stretch1 -->
A countdown wakes itself, which a real timer mustn't: polling a boiling egg a million times doesn't cook it any faster. A real timer finishes because something outside it happens, on another thread, and the waker is how that thread tells the runtime.

**Keeping a waker.** `cx.waker()` is only borrowed for the length of the poll. To wake the task later, keep a clone: `cx.waker().clone()` gives a `Waker` you own, which can be sent to another thread (it's `Send` and `Sync`) and woken from there with `waker.wake()`. The same future may be polled more than once before it's ready, and each poll may come with a different waker, if a runtime has moved the future to another task. Only the waker from the latest poll counts, so each poll replaces the one kept before. `new.will_wake(&old)` is `true` when two wakers would wake the same task, which lets you skip a clone you don't need.

Write a timer in two halves, in the way a channel has a sender and a receiver:

```rust
pub struct EggTimer { /* yours */ }
pub struct Ringer { /* yours */ }

impl EggTimer {
    pub fn new() -> (EggTimer, Ringer)
    pub fn start(time: Duration) -> EggTimer      // std::time::Duration
}

impl Ringer {
    pub fn ring(self)
}

impl Future for EggTimer {
    type Output = ();
}
```

- `EggTimer::new` makes a timer and its ringer. The timer is `Pending` until the ringer has rung, and `Ready(())` on every poll after that, from any thread.
- `ring` finishes the timer, and wakes the waker from the timer's latest poll, if it has been polled. A timer that's rung before it's ever polled is ready on its first poll.
- Polling a timer that hasn't rung wakes nobody. Only `ring` does that.
- `EggTimer::start(time)` gives a timer that rings itself once `time` has passed: it starts a thread of its own that sleeps for `time` with `std::thread::sleep` and then rings. Its time starts when it's made, as an egg timer's does when you turn it over.

The timer and its ringer share some state, and one of them may be on another thread, so it's the `Arc<Mutex<..>>` of Level 6. Since a ringer could ring at any moment, check whether it has rung and keep the waker under one lock, so a ring can't fall between them.

Three of these tests are by hand, with `poll_once` and the ringer rung from a thread of the test's own. One polls with one waker and then with a second, rings, and checks that only the second is woken. Two tests await timers on tokio, on spawned tasks, to show that your timer works on a real runtime. They say `#[tokio::test(flavor = "multi_thread", worker_threads = 2)]`, so a task may be polled on one thread and woken from another, and your `EggTimer` must be `Send` to be spawned. Their clock isn't paused, unlike every other test in this level: these timers sleep in real time on their own threads, and a paused clock would jump straight past the five-second limit while they slept. The times are a few milliseconds.

<!-- stage: stretch2 -->
The kitchen wants to know how hard each timer works: how many times it was polled before it was done.

**Polling a future inside a future.** A future that wraps another polls it from its own `poll`, passing on the same `Context`, so that whatever wakes the inner future wakes the task. To call the inner future's `poll`, you need it as a `Pin<&mut F>`. That's where pinning comes in.

**Why `Pin`.** An `async` block compiles to a hidden type that holds its local variables while it waits, and one of them may borrow another. If that struct were moved after it had been polled, the borrow would point at where it used to be. So once a future has been polled, it mustn't move, and `Pin<&mut F>` is a `&mut F` that promises exactly that: through it you can't move the value out or swap it for another, and in safe code you can't get the `&mut F` back.

Most types have no borrows into themselves, so moving them is always fine. They implement `Unpin`, an auto trait the compiler adds when every field is `Unpin`, and it means pinning makes no difference to them. Numbers, `String`, `Box<T>` and `Countdown` are all `Unpin`; an `async` block isn't. For an `Unpin` type, pinning costs nothing:

- `Pin::new(&mut value)` makes a `Pin<&mut T>` from a plain `&mut T`, and is only allowed when `T: Unpin`.
- A `Pin<&mut Self>` gives you `&mut` to the fields, `self.field += 1`, only when `Self: Unpin`.

For a future that isn't `Unpin`, pin it once and keep it where it is:

- `Box::pin(future)` moves it into a box on the heap, as a `Pin<Box<F>>`. The future never moves again, and the `Pin<Box<F>>` itself can be moved freely: it's `Unpin`, and it's a `Future` too.
- `std::pin::pin!(future)` pins it in place, on the stack of the function you're in, as a `Pin<&mut F>`, which can't outlive that function. `Pin<&mut F>` is also `Unpin` and a `Future`.

`pin.as_mut()` borrows a `Pin<&mut F>` from either, to poll with, and leaves the original for next time:

```rust
let mut toast = std::pin::pin!(async { 2 });     // an async block isn't Unpin
let first = toast.as_mut().poll(&mut cx);        // and can still be polled
```

Write:

```rust
pub struct Timed<F> { /* the future, and a count */ }

impl<F: Future + Unpin> Timed<F> {
    pub fn new(inner: F) -> Timed<F>
}

impl<F: Future + Unpin> Future for Timed<F> {
    type Output = (F::Output, u32);
}

pub fn timed<F: Future>(future: F) -> Timed<Pin<Box<F>>>
```

- `Timed` polls the future inside it each time it's polled, with the same `Context`, and counts each poll, the one that finishes included.
- When the future inside is ready, `Timed` is ready with its output and the count: a `Countdown::new(3)` comes out as `((), 4)`.
- `Timed` wakes nothing itself: the future inside decides that.
- `timed` wraps any future, `Unpin` or not, by pinning it in a box first.

Without the `Unpin` bound on the `Future` impl, `Pin::new(&mut self.inner)` is **E0277** "`F` cannot be unpinned". With it, `Timed::new(async { 1 })` is the same error at the call, "`{async block@...}` cannot be unpinned", with the note "consider using the `pin!` macro": the tests pass `Timed::new` a `Countdown`, an `EggTimer`, a `Pin<Box<dyn Future>>` and a future pinned with `pin!`, and pass `timed` an `async` block. Holding a `Pin<Box<F>>` inside `Timed` for every `F` would be the other way to write it, but the signatures above are the ones the tests use. One test awaits a `Timed` on tokio.

<!-- stage: stretch3 -->
The last piece is the one tokio has been doing all along: something that polls the first future, and sleeps until it's woken.

**Making a waker.** A `Waker` is built from any type that implements `std::task::Wake`, in an `Arc`. `wake` is the one method you must write; `wake_by_ref` has a default that clones the `Arc` and calls `wake`, and you can write it too, to save the clone. The waker that the tests count with is one of these:

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};

struct Doorbell(AtomicUsize);

impl Wake for Doorbell {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

let bell = Arc::new(Doorbell(AtomicUsize::new(0)));
let waker = Waker::from(Arc::clone(&bell));
let mut cx = Context::from_waker(&waker);
```

`Waker::from_raw`, the other way, takes a table of function pointers and is `unsafe`: called as it is, it's **E0133** "call to unsafe function `Waker::from_raw` is unsafe and requires unsafe function or block", and in an `unsafe` block the crate's `forbid` stops it with "usage of an `unsafe` block".

**Parking a thread.** `std::thread::park()` puts the current thread to sleep until another thread unparks it. `std::thread::current()` gives a `Thread` handle for the current thread, which can be sent to other threads, and `handle.unpark()` wakes it. An unpark that comes before the park isn't lost: each thread has a token that `unpark` sets, and `park` returns at once if it's set. `park` can also return for no reason at all, now and then, so a thread that parks checks again after it wakes.

Write two functions:

```rust
pub fn thread_waker() -> Waker
pub fn block_on<F: Future>(future: F) -> F::Output
```

- `thread_waker` gives a waker that unparks the thread that called `thread_waker`, from whichever thread it's woken.
- `block_on` runs `future` on the current thread until it's ready, and gives back its output. It polls the future, and each time it's `Pending`, parks the thread until the future's waker unparks it, then polls again. No tokio: the tests check that your future isn't polled inside a tokio runtime.
- It takes any future, `Unpin` or not, so it pins the future first: `pin!` does that on `block_on`'s own stack. Polling a `Pin<&mut F>` in a loop needs `as_mut()` each time: without it, the first poll moves the pin and the second is **E0382** "use of moved value: `future`".

```rust
let egg = block_on(async {
    EggTimer::start(Duration::from_millis(4)).await;
    "soft-boiled"
});
```

The tests run each `block_on` on a thread of its own with a five-second limit, so one that parks and is never unparked fails with "still waiting after 5 seconds for ...". One runs a `Timed` 20ms timer and checks it took no more than three polls: a `block_on` that polls in a loop instead of parking takes thousands. The tests can't tell your `block_on` from one borrowed from another crate, such as `futures::executor::block_on`; `Cargo.toml` has no dependencies, and the stage asks you to keep it that way. That part is taught, not checked.
