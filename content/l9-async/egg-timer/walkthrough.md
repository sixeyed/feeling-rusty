<!-- stage: core -->
A countdown needs one number, and its `poll` has two cases:

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

#[derive(Debug)]
pub struct Countdown {
    remaining: u32,
}

impl Countdown {
    pub fn new(ticks: u32) -> Countdown {
        Countdown { remaining: ticks }
    }

    pub fn remaining(&self) -> u32 {
        self.remaining
    }
}

impl Future for Countdown {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.remaining == 0 {
            return Poll::Ready(());
        }
        self.remaining -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}
```

The line that matters is `wake_by_ref`. A runtime polls a task when it's woken, and at no other time: that's what lets tokio run thousands of tasks on a few threads without spinning. A countdown that returns `Pending` without waking anything is simply never polled again. Under `#[tokio::test(start_paused = true)]` the runtime then has nothing to do, moves the paused clock on to the test's one-hour timeout, and the test fails; under `#[tokio::main]` the program would sit there for ever, using no CPU, which is the hardest kind of bug to spot.

Waking before returning, rather than after, sounds impossible to get wrong, since nothing runs after `return`. The rule is really about the order of events for futures woken by someone else: the waker must be where the waker-upper can find it before `Pending` goes back. Stretch 1 is that case.

An `async fn` is a `Future` the compiler writes for you. Each `.await` is a point where its `poll` can return `Pending`, and its locals are kept in the future between polls. When the inner future says `Pending`, the outer one says `Pending` too, with the same `Context` passed down, so the one waker reaches the innermost future that's actually waiting.

`tokio::task::yield_now()` is, near enough, the library's version of `Countdown::new(1)`: pending once, so other tasks get a turn, and asking to be polled again. The `Future` docs say a future that has returned `Ready` shouldn't be polled again, and what happens if it is is up to the future; `Countdown` just stays ready, but nothing should rely on that.

<!-- stage: stretch1 -->
The two halves share a flag and a waker:

```rust
#[derive(Default)]
struct Shared {
    rung: bool,
    waker: Option<Waker>,
}

pub struct EggTimer {
    shared: Arc<Mutex<Shared>>,
}

pub struct Ringer {
    shared: Arc<Mutex<Shared>>,
}

impl EggTimer {
    pub fn new() -> (EggTimer, Ringer) {
        let shared = Arc::new(Mutex::new(Shared::default()));
        let ringer = Ringer { shared: Arc::clone(&shared) };
        (EggTimer { shared }, ringer)
    }

    pub fn start(time: Duration) -> EggTimer {
        let (timer, ringer) = EggTimer::new();
        thread::spawn(move || {
            thread::sleep(time);
            ringer.ring();
        });
        timer
    }
}

impl Ringer {
    pub fn ring(self) {
        let waker = {
            let mut shared = self.shared.lock().unwrap();
            shared.rung = true;
            shared.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl Future for EggTimer {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut shared = self.shared.lock().unwrap();
        if shared.rung {
            return Poll::Ready(());
        }
        match &shared.waker {
            Some(waker) if waker.will_wake(cx.waker()) => {}
            _ => shared.waker = Some(cx.waker().clone()),
        }
        Poll::Pending
    }
}
```

The one lock in `poll` is what makes it safe. With two, one to check `rung` and one to store the waker, the ringer could ring between them: it finds no waker, wakes nobody, and the timer goes on to store a waker that nobody will ever wake. That's a lost wake-up, the async form of Level 6's check-then-act race, and no test can make it happen on demand, so it's taught, not checked. `ring` takes the waker out under the lock and wakes it after, so a task that's polled at once on another thread doesn't wait for the lock.

The `Future` docs say that over several polls, only the waker from the most recent should be woken. A future moves between wakers whenever it's handed on, from one `select!` to a spawned task, say. A timer that kept its first waker would wake a task that no longer has it, and the one that does would wait for ever. `will_wake` only saves a clone, since tokio usually polls a task with the same waker.

Dropping a `Ringer` without ringing leaves the timer pending for ever. A `Drop` impl could ring it, or set a "cancelled" flag as a oneshot channel does. And a thread for each timer is fine in a kitchen but not for a hundred thousand sleeps: tokio's timer is one driver that keeps every deadline in a wheel and wakes each task when its time comes.

<!-- stage: stretch2 -->
`Timed` counts, polls the future inside it, and passes the answer up:

```rust
pub struct Timed<F> {
    inner: F,
    polls: u32,
}

impl<F: Future + Unpin> Timed<F> {
    pub fn new(inner: F) -> Timed<F> {
        Timed { inner, polls: 0 }
    }
}

pub fn timed<F: Future>(future: F) -> Timed<Pin<Box<F>>> {
    Timed::new(Box::pin(future))
}

impl<F: Future + Unpin> Future for Timed<F> {
    type Output = (F::Output, u32);

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.polls += 1;
        let polls = self.polls;
        Pin::new(&mut self.inner)
            .poll(cx)
            .map(|output| (output, polls))
    }
}
```

`F: Unpin` is what makes both lines in `poll` safe. `Pin::new` needs it to make a `Pin<&mut F>` from `&mut F`, and `self.polls += 1` needs `Timed<F>` to be `Unpin` before `Pin<&mut Self>` will hand out `&mut`, which it is because both fields are. If `F` weren't `Unpin`, getting a `Pin<&mut F>` from a pinned `Timed` is called *pin projection*: it's sound only if `Timed` never moves `inner` once it's pinned, and writing it by hand takes `unsafe`, which waits for Level 10. The `pin-project` crate writes it for you:

```rust
#[pin_project::pin_project]
pub struct Timed<F> {
    #[pin]
    inner: F,
    polls: u32,
}
// in poll: let this = self.project(); this.inner is a Pin<&mut F>
```

So there are two ways to wrap a future that isn't `Unpin` without `unsafe`: box it, as `timed` does, at the cost of an allocation, or pin it on the stack with `pin!`, which costs nothing but can't leave the function it was pinned in. That's the choice you made in Polite fetcher, where `tokio::pin!(shutdown)` let `select!` poll `&mut shutdown` round a loop, and the reason Bus tracker's streams had to be `Unpin` for `next` to borrow them.

Holding a `Pin<Box<F>>` inside `Timed` for every `F` would be the other way to write it, boxing every future, `Unpin` or not.

The counts in the tests show what an `async` block is: `async { Countdown::new(2).await; Countdown::new(1).await; "toast" }` takes four polls, not five, because the poll in which the first countdown finishes goes straight on to the second one's first poll, all in one call.

<!-- stage: stretch3 -->
An executor for one future is a waker that unparks a thread, and a loop:

```rust
struct Unparker(Thread);

impl Wake for Unparker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

pub fn thread_waker() -> Waker {
    Waker::from(Arc::new(Unparker(thread::current())))
}

pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = thread_waker();
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
        thread::park();
    }
}
```

The park token is what makes this right. `Countdown` wakes itself inside `poll`, before `park` is reached; the unpark sets the token, and `park` returns at once. An `EggTimer` rung from another thread unparks whenever it likes, before or after the park. And if `park` returns for no reason, the loop just polls once more and gets `Pending`. The `std::task::Wake` docs have much the same example.

`Waker::from_raw`, the other way to make a waker, is `unsafe`: **E0133** "call to unsafe function `Waker::from_raw` is unsafe and requires unsafe function or block", and inside an `unsafe` block the crate's `forbid` gives "usage of an `unsafe` block".

It has a weakness the `park` docs point out: any code that parks the same thread, such as a `println!` inside the future's `poll` (the docs' own example), can use up the token meant for `block_on`. The `futures` crate's executor keeps a flag of its own beside the park, and `pollster` waits on a `Mutex` and `Condvar` instead, so neither depends on the token alone.

What a runtime adds is everything this one leaves out. Many tasks, not one, each with its own waker that puts it back on a run queue. A reactor, the "driver" in tokio's docs, that asks the operating system (epoll, kqueue) which sockets are ready and wakes their tasks, so I/O needs no thread of its own. A timer driver, in place of a thread for each sleep. And a pool for `spawn_blocking`. tokio's current-thread runtime runs all of that but the `spawn_blocking` pool, which always has threads of its own, on the thread that calls its `block_on`, which is what `#[tokio::test]` gives you. The multi-thread runtime starts a worker for each core and lets idle workers steal tasks from busy ones, which is why spawned futures must be `Send`. `async-std` and `smol` are other runtimes with the same parts, and a future that only uses `std`, like these, runs on any of them.
