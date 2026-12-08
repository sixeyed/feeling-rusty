<!-- stage: core -->
The ship's end sends until the quay closes; the crane's end receives until it has enough or the quay closes; `sail_in` wires one to the other across two threads.

```rust
use std::sync::mpsc::{self, Receiver, SendError, Sender};
use std::thread::{self, JoinHandle};

pub fn deliver(quay: &Sender<Container>, manifest: Vec<Container>) -> Vec<Container> {
    let mut hold = manifest.into_iter();
    while let Some(container) = hold.next() {
        if let Err(SendError(bounced)) = quay.send(container) {
            let mut aboard = vec![bounced];
            aboard.extend(hold);
            return aboard;
        }
    }
    Vec::new()
}

pub fn sail_in(manifest: Vec<Container>) -> (Receiver<Container>, JoinHandle<Vec<Container>>) {
    let (tx, rx) = mpsc::channel();
    let ship = thread::spawn(move || deliver(&tx, manifest));
    (rx, ship)
}

pub fn unload(quay: &Receiver<Container>, count: usize) -> Vec<Container> {
    let mut landed = Vec::new();
    for _ in 0..count {
        match quay.recv() {
            Ok(container) => landed.push(container),
            Err(_) => break,
        }
    }
    landed
}
```

`deliver` keeps the manifest's iterator in a variable, `hold`, instead of handing it to a `for` loop, because a `for` loop owns its iterator and nobody else can touch it. Once a send fails, `extend(hold)` takes everything the loop hadn't reached. A `for` loop with a `Vec` that, once anything is in it, collects the rest is as good.

The container that failed comes back in the `SendError`, so nothing is cloned and nothing is lost. That's the deal a channel makes: `send` takes ownership, and gives it back only if nobody could receive it. E0382's help, to clone the container before sending it, would make a second container, one on the quay and one still aboard. That the compiler won't let a sender keep what it sent is the point of a channel: no two threads ever hold the same container, so there's nothing for them to fight over. Sending needs only `&Sender`, which is why `deliver` borrows it.

In `sail_in`, the channel is made on the calling thread. `move` gives the `Sender` to the ship's closure, and the `Receiver` goes back to the caller. `deliver(&tx, manifest)` only borrows `tx`, so without `move` the closure would borrow it, and `spawn` refuses a borrow. When `deliver` returns, the closure ends and drops `tx`: that's how the crane will learn the ship has finished, in the next stage.

`unload` calls `recv` at most `count` times, so asking for 0 never waits. Checking the count after a `recv`, instead of before, waits for a container that nobody may ever send. `recv`'s `Err` carries no information beyond "closed", so the `match` ignores it. Unwrapping it would turn the end of a ship into a panic.

<!-- stage: stretch1 -->
The crane loops over the `Receiver`, and the loop ends when the channel does:

```rust
pub fn unload_all(quay: Receiver<Container>) -> Vec<Container> {
    let mut landed = Vec::new();
    for container in quay {
        landed.push(container);
    }
    landed
}

pub fn start_crane(quay: Receiver<Container>) -> JoinHandle<Vec<Container>> {
    thread::spawn(move || unload_all(quay))
}
```

`for container in quay` calls `recv` again and again, and stops at the first `Err`. `quay.into_iter().collect()`, or `quay.iter().collect()`, is the same thing in one line.

The end is exact, not a guess. A channel reports itself closed only when it is empty *and* every `Sender` has been dropped, so the crane can't stop with a container still on the quay, and it can't stop while a ship could still send one. The ship's thread drops its `Sender` when it finishes its manifest, after its last `send`, so the last thing the crane receives is the last container, and the next `recv` is the `Err`. No timing is involved: however slowly either thread runs, that's the order.

A tempting alternative is `try_recv` in a loop, stopping at the first `Err`. That stops whenever the quay happens to be empty for a moment, which is a race: if the crane gets ahead of the ship, it goes home early. `recv` waits; that's what makes the loop right. (`try_recv` is for a thread with other work to do between looks, and `recv_timeout(duration)`, which waits up to a limit, is what the tests' helper uses to give up after two seconds.)

`unload(&quay, usize::MAX)` would pass these tests too, since `unload` stops when the channel closes. It says "a very large number" when what you mean is "until the end", and the loop says that.

In `start_crane`, the closure uses `quay` by value, since `unload_all` takes it, so it's captured by value even without `move`; with `move` it says so. A `Receiver` is `Send`, so it can go to the crane's thread, and it can't be cloned, so there it stays: one consumer. A crane that starts before anything is sent waits in `recv` until something is.

<!-- stage: stretch2 -->
One `Sender` per ship, and none left over when the crane starts:

```rust
pub fn harbour(ships: Vec<Vec<Container>>, alongside: fn()) -> Vec<Container> {
    let (tx, rx) = mpsc::channel();
    let fleet: Vec<JoinHandle<Vec<Container>>> = ships
        .into_iter()
        .map(|manifest| {
            let tx = tx.clone();
            thread::spawn(move || {
                alongside();
                deliver(&tx, manifest)
            })
        })
        .collect();
    drop(tx);
    let landed = unload_all(rx);
    for ship in fleet {
        ship.join().expect("a ship's thread panicked");
    }
    landed
}
```

The clone is made in the `map` closure, outside the thread's closure, and moved in, so each ship owns one. Shadowing the name, `let tx = tx.clone()`, keeps `deliver(&tx, ...)` reading the same as it did in `sail_in`.

`drop(tx)` is the line the stage is about. After the `map`, there are as many `Sender`s as ships, plus the original. The original never sends anything, but the channel can't know that: it stays open while any `Sender` exists, and `unload_all` would wait for ever. Dropping it leaves only the ships', and the quay closes when the last ship finishes. With no ships at all, it closes at once. Two other ways work. Doing the spawning in a block that `tx` is moved into drops it at the block's end. Moving the original into the last ship instead of a clone works too, but needs a special case for a harbour with no ships, where the original is left over.

The `collect` matters as much as it did in Pizza ovens: without it, the lazy chain wouldn't spawn anything until something pulled on it. All the ships are started before the crane begins, and the barrier test checks it. Joining after unloading is tidy; with an unbounded channel no ship ever waits, so joining first wouldn't hang here, but it would in the next stage.

What's guaranteed: everything every ship sent arrives once, and each ship's containers arrive in the order that ship sent them, because one thread sends them in order down a channel that keeps order. What isn't: how ships interleave. Run it twice and you may see AUR-1, BEL-1, AUR-2 one time and AUR-1, AUR-2, BEL-1 the next. A test that checks the whole order passes or fails by luck, which is why these tests compare sorted lists and each ship's own sequence.

<!-- stage: stretch3 -->
`fill_quay` never waits; `work_the_quay` waits, with a crane at work on the other side:

```rust
use std::sync::mpsc::{SyncSender, TrySendError};

pub fn fill_quay(capacity: usize, manifest: Vec<Container>) -> (Receiver<Container>, Vec<Container>) {
    let (tx, rx) = mpsc::sync_channel(capacity);
    let mut hold = manifest.into_iter();
    while let Some(container) = hold.next() {
        match tx.try_send(container) {
            Ok(()) => {}
            Err(TrySendError::Full(bounced) | TrySendError::Disconnected(bounced)) => {
                let mut aboard = vec![bounced];
                aboard.extend(hold);
                return (rx, aboard);
            }
        }
    }
    (rx, Vec::new())
}

pub fn work_the_quay(
    tx: SyncSender<Container>,
    rx: Receiver<Container>,
    manifest: Vec<Container>,
) -> Vec<Container> {
    let ship = thread::spawn(move || {
        for container in manifest {
            if tx.send(container).is_err() {
                break;
            }
        }
    });
    let landed = unload_all(rx);
    ship.join().expect("the ship's thread panicked");
    landed
}
```

`fill_quay` is `deliver` with `try_send`. `Disconnected` can't happen, because `fill_quay` holds the `Receiver` until it returns, but the `match` must still cover it, and an or-pattern, `Full(bounced) | Disconnected(bounced)`, handles both in one arm. With `send` in its place, `fill_quay` would wait for room on a quay that nobody is unloading: for ever. When `fill_quay` returns, its `SyncSender` is dropped, so the caller's `Receiver` sees the quay closed once the containers on it have been taken.

In `work_the_quay`, the crane has to be working while the ship sends. Join the ship before unloading, or send from the calling thread, and the ship fills the quay and waits for room that only the crane can make, while the crane waits for the ship: neither moves again. That's a deadlock, made of nothing but channels.

`work_the_quay` takes the quay's two ends rather than a capacity, so the bound is in its signature: the ship can only send on a `SyncSender`, and an unbounded `channel()` has no way in. Because of the bound, at every moment the ship has sent at most `capacity` containers more than the crane has taken, since each `send` past that waits for a `recv`. How far ahead it actually gets on a given run depends on how fast each thread runs, which is why no test looks at it: `fill_quay`'s tests show the bound where nothing else is running.

`sync_channel(0)` passes each container hand to hand: every `send` waits for a `recv`. It's the tightest back-pressure there is, and it still works here, because the crane is always there to take.
