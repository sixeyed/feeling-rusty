Port Calder handles container ships. A ship comes alongside, its containers go ashore one at a time onto the quay, and a crane lifts each one away. You're writing the harbour's library: every ship works on a thread of its own, and the quay between a ship and a crane is a channel.

<!-- stage: core -->
The last two challenges shared one value between threads, behind an `Arc` and a lock. A channel is the other way for threads to work together, and nothing is shared: one thread sends a value, another receives it, and ownership goes with it, so there's nothing to lock.

`std::sync::mpsc::channel()` makes one and returns its two ends, a `Sender<T>` and a `Receiver<T>`. ("mpsc" is "multiple producer, single consumer"; stretch 2 is about the multiple producers.) Here's a weather station sending a reading to the thread that started it:

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();
let station = thread::spawn(move || {
    let reading = String::from("12.5C, wind SW");
    tx.send(reading).unwrap();
    // reading has gone: it belongs to whoever receives it now
});
let reading = rx.recv().unwrap();   // waits until a reading arrives
station.join().unwrap();
```

- `send(value)` moves the value onto the channel. It never waits: a `channel()` has no limit. It returns `Result<(), SendError<T>>`, an `Err` only if the `Receiver` has been dropped, and the `Err` hands the value back: the pattern `Err(SendError(value))` gets it. `SendError` is in `std::sync::mpsc`.
- `recv()` takes the oldest value off the channel, waiting until there is one. It returns `Result<T, RecvError>`, an `Err` only when the channel is empty and every `Sender` has been dropped, so nothing more can come.
- Values sent from one `Sender` arrive in the order they were sent.
- A value can go to another thread down a channel only if its type is `Send`, Call centre's trait. A `Container` is.

The compiler works out the channel's `T` from how you use its ends. If nothing pins it yet, perhaps because the rest of the function is still a `todo!()`, you get **E0282** "type annotations needed", "cannot infer type of the type parameter `T` declared on the function `channel`"; if the `Sender`'s first use is a `move` into a thread, it's **E0283** "type annotations needed", with "the type must implement `Send`". Write the rest of the function, or name the type: `mpsc::channel::<Container>()`.

The starter has the harbour's container:

```rust
pub struct Container { pub id: String, pub tonnes: u32, pub bound_for: String }   // Container::new("AUR-1", 12, "Leeds")
```

and three functions to write:

```rust
pub fn deliver(quay: &Sender<Container>, manifest: Vec<Container>) -> Vec<Container>
pub fn sail_in(manifest: Vec<Container>) -> (Receiver<Container>, JoinHandle<Vec<Container>>)
pub fn unload(quay: &Receiver<Container>, count: usize) -> Vec<Container>
```

- `deliver` sends the manifest's containers down the quay one at a time, in order, on whatever thread calls it. If the quay has closed (its `Receiver` has gone), it returns the containers still aboard, in manifest order, starting with the one that came back; otherwise an empty `Vec`.
- `sail_in` makes a new channel and starts a thread, the ship, that delivers the manifest down it. It returns at once with the channel's `Receiver` and the ship's `JoinHandle`; joining the ship gives what `deliver` left aboard.
- `unload` takes `count` containers off the quay, in the order they arrive, waiting for each one. If the channel closes first, it returns what it got. `unload(&quay, 0)` returns at once.

```rust
let (quay, ship) = sail_in(vec![Container::new("AUR-1", 12, "Leeds"), Container::new("AUR-2", 9, "York")]);
unload(&quay, 5)       // [AUR-1, AUR-2]: the ship finished, and its Sender went with it
ship.join().unwrap()   // []: nothing left aboard
```

Add `use std::sync::mpsc;` and `use std::thread;` to the top of `src/lib.rs`; the starter imports only the types in the signatures.

`send` takes the container by value, and from then on it's the quay's. Write anything after the `send` that still uses it, such as pushing it onto the list of what's left aboard in case the send failed, and you get **E0382** "use of moved value: `container`" (or "borrow of moved value: `container`" if you only read a field), with "value moved here" at the `send`. If a send fails, the container comes back inside the `Err`. A ship's closure that only borrows its `Sender` gets Pizza ovens' **E0373**; the cure is the same `move`.

The tests that receive wait up to two seconds for an answer, failing with "still waiting after 2 seconds for ...: is something waiting for a container that will never come?", or at once with "the thread running ... panicked before answering" if your code panics, its own message above. One test checks the ship has a thread of its own with `ship.thread().id()`, the id of the thread a `JoinHandle` is for.

<!-- stage: stretch1 -->
`unload` has to be told how many containers to expect, and usually nobody knows: a ship sends what it has, and the crane works until the ship is done. The channel says when that is. When every `Sender` has been dropped and the channel is empty, the channel is closed: `recv` returns `Err`, and nothing more can ever arrive. A ship's thread owns its `Sender`, so when the thread finishes, the `Sender` is dropped with it, and the channel closes behind the last container.

A `Receiver` works with `for`, as the collections in Race results do:

- `for container in quay` takes each value as it arrives, waiting when there's none yet, and the loop ends when the channel closes. It uses up the `Receiver`, as `for x in v` uses up a `Vec`.
- `quay.iter()`, or `for container in &quay`, does the same and only borrows the `Receiver`. It's an iterator like any other: `quay.iter().collect()` works.

```rust
let (tx, rx) = mpsc::channel();
thread::spawn(move || {
    for minutes in [5, 10, 15] {
        tx.send(minutes).unwrap();
    }
});                                       // the thread ends, and tx is dropped with it
for minutes in rx {
    println!("the bus is {minutes} minutes late");   // three times; then the loop ends
}
```

Add two functions:

```rust
pub fn unload_all(quay: Receiver<Container>) -> Vec<Container>
pub fn start_crane(quay: Receiver<Container>) -> JoinHandle<Vec<Container>>
```

- `unload_all` unloads everything that comes down the quay, in the order it arrives, on the calling thread, and returns when the channel closes.
- `start_crane` starts a crane on a thread of its own that does what `unload_all` does, and returns its handle at once. Joining the crane gives what it landed.

```rust
let (quay, ship) = sail_in(manifest);   // a ship of any size
let crane = start_crane(quay);
crane.join().unwrap()                   // the whole manifest, in order
```

A `Receiver` can be moved to another thread, as a `Sender` can, but there's only ever one of it. It has no `clone`, and trying gives **E0599** "no method named `clone` found for struct `std::sync::mpsc::Receiver<T>` in the current scope". That's the "single consumer": one quay, one crane.

The tests sail in ships of several sizes, from none to twelve, and one sends from the test itself after the crane has started, so the crane is waiting before anything arrives. If the unloading doesn't stop when the channel closes, they fail after two seconds with "still waiting after 2 seconds for ...: does the unloading stop when the channel closes?"

<!-- stage: stretch2 -->
Port Calder has several ships alongside at once, and they all land onto one quay, for one crane. A channel has one `Receiver`, but a `Sender` can be cloned as often as you like, and every clone sends down the same channel.

```rust
let (tx, rx) = mpsc::channel();
let north = tx.clone();                        // two Senders, one channel
thread::spawn(move || north.send("north gate").unwrap());
thread::spawn(move || tx.send("south gate").unwrap());
let gates: Vec<&str> = rx.iter().collect();    // both, in either order; it ends when both threads have
```

Add one function:

```rust
pub fn harbour(ships: Vec<Vec<Container>>, alongside: fn()) -> Vec<Container>
```

- `ships` has one manifest for each ship. Every ship comes alongside at once, each on a thread of its own with a `Sender` of its own, and delivers its manifest down one shared quay with `deliver`.
- The calling thread is the crane. It unloads everything, and `harbour` returns it all, in the order it landed, when the quay closes. No ships, or ships with nothing aboard, land nothing.
- Each ship's thread calls `alongside()` once, before it sends anything. It's a signal the tests use, like Pizza ovens' `ready`, and it's a `fn()` too, so it's `Copy` and every ship's `move` closure gets a copy of its own. Outside the tests it does nothing: `harbour(ships, || {})`.

The order the containers land in is this stage's first lesson in what concurrency promises and what it doesn't. Each ship sends from its own thread, in manifest order, and the channel keeps them in that order, so AUR-2 always lands after AUR-1. Nothing orders one ship's containers against another's. The ships' threads run at the same time, whichever sends first lands first, and that can change from one run to the next. So the tests never check the whole order. They check that every container landed exactly once, by sorting what landed and what was sent and comparing the two, and that each ship's containers landed in its own order, by picking them out by their ids (`AUR-1`, `BEL-1`, ...) and comparing them with that ship's manifest.

Each ship's thread needs a `Sender` it owns. A `move` closure in a `for` loop that uses the one `tx` gets **E0382** "use of moved value: `tx`", with "value moved into closure here, in previous iteration of loop"; in a `map` closure, the same thing is **E0507** "cannot move out of `tx`, a captured variable in an `FnMut` closure". Both have the help "consider cloning the value before moving it into the closure", and this time it's right: a clone for each ship.

Then comes the mistake this stage is about. When it happens, every one of the stage's tests fails after two seconds with "still waiting after 2 seconds for the harbour to finish unloading: is a sender still alive?" The channel closes only when every `Sender` has gone, and the original `tx` is one of them. Work out what is still alive while the crane waits, and get rid of it before the crane starts; there is more than one way. Whichever you choose, a harbour with no ships must still close its quay.

One test checks that the ships are alongside at once. Its `alongside` records which thread called it and then waits at a `std::sync::Barrier`, which holds threads back until a set number of them, here three, are waiting at it. If the ships sail one after another, or `alongside` is called on the crane's thread, the first ship waits for ever for the other two, and the test fails after two seconds with "still waiting after 2 seconds for three ships that each wait until all three are alongside: is a sender still alive, or is a ship waiting for one that hasn't sailed?" If it gets an answer, it checks that `alongside` was called on three different threads, none of them the crane's: "alongside should be called once by each ship's thread", "alongside should be called on the ship's own thread", "two ships shared a thread".

<!-- stage: stretch3 -->
A `channel()` has no limit. If ships send faster than the crane can lift, containers pile up on the quay, and in a program that pile is memory: a fast producer and a slow consumer can use as much as there is. A bounded channel stops that. `mpsc::sync_channel(n)` makes a channel that holds at most `n` values, and returns a `SyncSender<T>` and the same `Receiver<T>` as before:

- `send` on a `SyncSender` waits while the channel is full, until the receiver takes something off. The producer is held to the consumer's pace, which is called back-pressure. It still returns `Err(SendError(value))` if the receiver has gone.
- `try_send` never waits. It returns `Result<(), TrySendError<T>>`: `Err(TrySendError::Full(value))` at once if there's no room, or `Err(TrySendError::Disconnected(value))` if the receiver has gone, each with the value handed back. `TrySendError` is in `std::sync::mpsc`.
- `sync_channel(0)` has no room at all. Each `send` waits until the receiver takes that value from it, hand to hand: a rendezvous.
- A `SyncSender` can be cloned, as a `Sender` can, and the `Receiver` works as it always has, `for` loops included.

```rust
use std::sync::mpsc::{self, TrySendError};

let (tx, rx) = mpsc::sync_channel(1);
tx.try_send("first").unwrap();                          // room for one
if let Err(TrySendError::Full(turned_away)) = tx.try_send("second") {
    println!("no room for {turned_away}");              // full: it comes straight back
}
rx.recv().unwrap();                                     // "first"; now there's room again
```

Add two functions:

```rust
pub fn fill_quay(capacity: usize, manifest: Vec<Container>) -> (Receiver<Container>, Vec<Container>)
pub fn work_the_quay(tx: SyncSender<Container>, rx: Receiver<Container>, manifest: Vec<Container>) -> Vec<Container>
```

- `fill_quay` lands what it can on a new quay with room for `capacity` containers, with nobody unloading, on the calling thread, and never waits. It returns the quay's `Receiver`, holding the containers that fitted, and the containers that didn't, in manifest order. With room for three and five aboard, three land and two stay aboard.
- `work_the_quay` unloads a whole ship through a quay the caller has already made, given as its two ends, `tx` and `rx`, from `sync_channel`. The ship is a thread of its own that sends each container on `tx` with `send`, waiting whenever the quay is full, and the calling thread is the crane, unloading from `rx`. It returns everything landed, in order, and works for a quay of any size, 0 included. `SyncSender` is in `std::sync::mpsc`.

```rust
let (quay, left_aboard) = fill_quay(3, manifest_of_five);
quay.iter().count()    // 3
left_aboard.len()      // 2
let (tx, rx) = mpsc::sync_channel(2);
work_the_quay(tx, rx, manifest_of_nine)   // all nine, in order
```

`deliver` takes a `&Sender`, and a `SyncSender` is a different type: hand it one and you get **E0308** "mismatched types", "expected `&Sender<Container>`, found `&SyncSender<Container>`". The ship's loop in `work_the_quay` is yours to write again. A `match` on `try_send`'s result that handles `Full` and forgets the other `Err` gets **E0004** "non-exhaustive patterns: `Err(TrySendError::Disconnected(_))` not covered".

If something sends to a full quay that nobody will ever take a container off, it waits for ever, and the test fails after two seconds with "still waiting after 2 seconds for ...: is a ship waiting for room on a full quay?"
