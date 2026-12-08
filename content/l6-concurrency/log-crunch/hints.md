<!-- stage: core -->
`crunch_chunks` is a pattern you've written before. The pool is where the thinking is: how does a worker find out which chunk is next, what stops two workers being given the same one, and how do the reports get back into chunk order when the workers finish in any order?

---

`crunch_chunks` is Pizza ovens' `bake_all`: every handle collected before any is joined. For the pool, any of the level's ways to share can hand out the chunks: an `AtomicUsize` whose `fetch_add` gives each caller a different number in one operation (Toll booth), or a `Mutex` around a queue or an iterator (Box office). `thread::scope` (Call centre) lets the workers borrow the chunks rather than own them. A thread's join handle can carry back more than one value.

---

The hard part is the worker's loop in `crunch_pool`. Whatever hands out the chunks, taking one has to be a single step no two workers can share, with the crunching outside it. Then decide how each report gets back to the caller still knowing which chunk it was. `crunch_chunks` starts every thread before it joins any, and `total` is one fold.

<!-- stage: stretch1 -->
The dashboard rule is about what's in the map between one guard and the next. If every line takes the lock, what can the dashboard see in between?

---

Call centre's operators each kept a tally of their own and handed it in at the end. Box office's rule was that whatever must happen together happens under one guard. And as in Box office's `serve`, every worker needs an `Arc` of its own, cloned before its `move` closure.

---

The place is the worker's closure in `tally_statuses`: a chunk's counts should reach the shared map under a single guard, so the counting has to happen somewhere only that worker can see. `tally_statuses` itself mustn't return while any worker could still hold its clone.

<!-- stage: stretch2 -->
For `stream_errors`, count the `Sender`s: who holds each one, and when does it go? For `page_errors`, something has to remember which paths have been paged. Who should own that memory?

---

`stream_errors` is Harbour's cloned senders, one per worker, with the original gone once the workers have theirs. For the pager, the memory is a `HashSet` of paths, and its `insert` returns whether the path was new. Either the workers share it behind a lock (Box office), or one thread owns it and needs no lock at all, sitting between two channels.

---

In `stream_errors`, each worker's clone is made before its `move` closure, and the original goes when the function returns the receiver. In `page_errors`, the decision sits in one place: the loop of whichever thread hands a hit on, the forwarding thread or the worker about to send. There, looking at the set and recording the path are one step, not a look and then a record with a gap between them.

<!-- stage: stretch3 -->
Why does `thread::spawn` refuse a closure that borrows `lines`, and what would have to be true about the threads for the borrow to be safe? And which of the level's locks lets readers in together?

---

Call centre's `thread::scope` lets threads borrow for the length of a scope. Box office's `RwLock` lets any number of `read()` guards in at once, and a `write()` guard alone. `chunks(n)` hands out borrowed pieces of a slice, and `div_ceil` sizes them.

---

In `slowest`, size the pieces so there are at most `workers` of them and the size is never 0, and give each piece a scoped thread that returns its best time and line. The search of one piece belongs in a private helper whose signature ties the line it returns to the piece's lifetime, not to `self`'s. For ties, in the helper and when the pieces' answers are combined in order, only a strictly larger time replaces the best so far.
