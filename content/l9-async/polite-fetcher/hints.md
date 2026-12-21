<!-- stage: core -->
Calling `fetch` builds a future and starts nothing. If you await each one inside the loop, how many requests are running at once? And once several are running together, which one will you hear from first?

---

A `JoinSet`, from Launderette's closing time, runs a task for each future and gives back results as they finish, not in the order you spawned them. A task can't borrow from the caller, but the future `fetch` returns is already `Send + 'static`: it's what can go on the task, with something that says which URL it belongs to.

---

The work is all in `fetch_all`, and the part to think about is where each result goes when it arrives out of order. What could you set up before the first result comes in, so that every URL's result has somewhere to land?

<!-- stage: stretch1 -->
Think of the limit as a bowl of `n` tokens. A request has to hold one while it's in flight and put it back when it's done, however it ends. When the bowl is empty, who should do the waiting: your loop, or the request's own task?

---

`tokio::sync::Semaphore` is the bowl, shared between tasks through an `Arc`. The permit is only held while it's bound to a name: `let _ = ...` drops it on the spot. `Semaphore::MAX_PERMITS` is the largest count `new` accepts, which makes a good "no limit", and `usize::clamp` keeps a number between two bounds.

---

Two places. `Fetcher` gets a field for the limit, and since its default isn't zero, `Default` is written by hand rather than derived. In `fetch_all`, the waiting for a slot moves inside each spawned task, ahead of the request's own `.await`; the loop that spawns stays as quick as it was.

<!-- stage: stretch2 -->
One URL may now need several calls to `fetch`, with pauses in between. That belongs inside the URL's own task, so the task needs the fetch function itself, not one future made from it. And is a request that's sleeping before its next try in flight?

---

`tokio::time::timeout` gives `Err(Elapsed)` when time runs out, and drops the request. `tokio::time::sleep` is the pause. To call `fetch` from many tasks, put it in an `Arc`; that's what its `Send + Sync + 'static` bounds are for. A `Duration` multiplies by a whole number, and `saturating_mul` won't overflow.

---

The task's work splits in two: a single attempt, which is where the slot's permit and the time limit belong, and a loop around it that decides whether to try again and how long to wait first. The permit has to be dropped before that wait starts, so look at which of the two scopes it lives in. Each task can take a clone of the `Fetcher` for its settings.

<!-- stage: stretch3 -->
You're now waiting for two different things at once: the next task to finish, or the shutdown. Whichever comes first decides what happens next, and you keep doing that until one of them ends it.

---

A `select!` in a loop, as in Taxi rank's dispatcher, with `shutdown` pinned and lent to it with `&mut`, as the brief shows. `abort_all` asks every task to stop, but it doesn't wait and doesn't empty the set: `join_next` still gives back an `Err` for each task it stopped.

---

`fetch_all`'s body moves into `fetch_until`. In its loop, the shutdown branch is the one to think hardest about: what is still in the set after `abort_all`, how you know every request has been dropped before you return, and what happens to a result that came in at the same moment. The URLs that never got a result are turned into `Cancelled` where the outcomes are built.
