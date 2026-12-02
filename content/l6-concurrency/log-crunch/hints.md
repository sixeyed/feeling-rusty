<!-- stage: core -->
Starting a thread and getting its answer back are two separate steps. If you wait for each thread right after starting it, how many are ever running at once?

---

`thread::spawn` takes a closure and returns a `JoinHandle<T>`, where `T` is whatever the closure returns. The closure has to be `move` so the thread owns its chunk. `handle.join()` blocks until that thread is done and gives you a `Result<T, _>`.

---

In `crunch_chunks`, do two passes. First turn `chunks.into_iter()` into a `Vec` of handles, each from `thread::spawn(move || ChunkReport { stats: crunch_chunk(&chunk), thread: thread::current().id() })`. Then map the handles, in order, through `.join().expect(..)` and collect. For `total`, fold over the reports starting from `Stats::default()` using `merge`.

<!-- stage: stretch1 -->
Every worker needs its own handle on the same map, and only one of them may touch the map at a time. Which part of `Arc<Mutex<..>>` solves which of those problems?

---

`Arc::clone(&tally)` makes another owner of the same mutex; move one clone into each thread. `tally.lock().unwrap()` gives a guard that derefs to the `HashMap` and unlocks when it is dropped. `*map.entry(status).or_default() += 1` handles both new and existing keys.

---

In the loop over chunks, clone the `Arc` *before* the `move` closure so the closure captures the clone, not the original. Inside the thread, parse each line with `Entry::parse`, skip the `None`s, and bump the count under the lock. Keep the `JoinHandle`s and join them all before returning: that is what guarantees the clones have been dropped.

<!-- stage: stretch2 -->
A channel stays open for as long as any sender exists. Count the senders in your function: who holds each one, and when does it go away?

---

`mpsc::channel()` gives `(Sender<T>, Receiver<T>)`. `Sender` is `Clone`, and the receiver's iterator ends only when *every* sender has been dropped. `chunks.into_iter().enumerate()` gives you the chunk index to put in each `ErrorHit`.

---

Create the channel, then for each `(index, chunk)` clone `tx` and move the clone into a spawned thread that sends an `ErrorHit` for each parsed entry where `is_error()` is true. Don't keep or join the handles. The original `tx` must be dropped before the caller starts reading: letting it fall out of scope when the function returns `rx` is enough, as long as you didn't move it somewhere long-lived.

<!-- stage: stretch3 -->
Why does `thread::spawn` refuse a closure that borrows `lines`? What would have to be guaranteed about the threads for the borrow to be safe?

---

`thread::scope(|s| { .. })` guarantees every thread started with `s.spawn(..)` is joined before `scope` returns, so those threads may borrow from the enclosing function. `slice.chunks(n)` yields borrowed sub-slices. `RwLock` has `.read()` for shared access and `.write()` for exclusive access, both returning guards.

---

Work out a chunk size with `lines.len().div_ceil(workers.max(1)).max(1)`. Inside `thread::scope`, spawn one thread per `lines.chunks(size)`; each takes a read guard, walks its chunk and returns `Option<(u64, &'a str)>` for its slowest non-ignored line, replacing its best only when a line is strictly slower. Join the handles in order and keep the first of the largest times, again replacing only on strictly greater, so earlier chunks win ties. A small private helper method with its own `'a` keeps the lifetimes readable.
