<!-- stage: core -->
There are three jobs here. `deliver` is the ship's end of the quay, `unload` is the crane's end, and `sail_in` puts a ship on a thread of its own and hands the crane's end back to the caller. For each end, work out what it should do when the other end has gone.

---

`send` moves the container onto the channel and, when it fails, hands it back inside `SendError`. `recv` returns `Err` once every `Sender` has been dropped and the channel is empty. A thread that owns a `Sender` drops it when it finishes. A `move` closure, as in Pizza ovens, is how a thread comes to own something.

---

In `deliver`, a failed `send` is where the ship stops, and what's left aboard is the container in the `Err` followed by whatever the loop hadn't reached yet, so the loop has to leave the rest of the manifest somewhere you can still get at it. In `sail_in`, the channel is made before the `spawn`, and its two ends go different ways. In `unload`, a `recv` that fails ends the unloading early.

<!-- stage: stretch1 -->
`unload` needed a count because nothing else told it when to stop. Something else does now: what happens to the channel when the ship's thread finishes?

---

A channel is closed once every `Sender` has been dropped and it's empty. `for x in rx` waits for each value and ends when the channel closes; `rx.iter()` does the same, and works with `collect`. A `Receiver` can be moved into a thread but not cloned.

---

`unload_all` has no count anywhere: its loop ends when the channel does. In `start_crane`, the crane's thread has to own the `Receiver`, and the caller mustn't wait for the crane.

<!-- stage: stretch2 -->
Every ship needs a way to send of its own, and the crane needs to know when they've all finished. Count the `Sender`s that exist while the crane is waiting.

---

`tx.clone()` gives another `Sender` on the same channel. `drop(value)` drops a value there and then, before the end of its scope. `alongside` is a `fn()`, `Copy`, like Pizza ovens' `ready`.

---

In `harbour`, each ship's clone is made outside its closure, in the loop or `map` that spawns it, and moved in. The line that matters most is just before the calling thread starts to unload: by then the only `Sender`s left anywhere must be the ships' own.

<!-- stage: stretch3 -->
`fill_quay` has nobody unloading, so it must never wait. `work_the_quay` has a crane, so its ship can wait, as long as the crane is already at work when it does.

---

`sync_channel(capacity)` gives a `SyncSender` with room for that many. `try_send` answers at once and hands the container back in `TrySendError::Full` when there's no room; `send` waits for room. The `Receiver` is the same type as ever, so `unload_all` will take it.

---

In `fill_quay`, the first `Full` is where landing stops, and what's left aboard is gathered as `deliver` gathers it. In `work_the_quay`, the crane has to be at work while the ship is still sending, so nothing the calling thread does before it starts unloading may wait for the ship.
