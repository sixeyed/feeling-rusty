<!-- stage: core -->
Calling an `async fn` or building an `async` block does nothing by itself; something has to drive the future. If you `.await` each request inside the loop, which requests are running at the same time?

---

`tokio::spawn` starts a future running as an independent task. `tokio::task::JoinSet` holds a group of spawned tasks and hands back their results one at a time with `join_next().await`, in the order they *finish*. That isn't the order you need, so each task should say which URL it was for.

---

Loop over `urls.iter().enumerate()`. For each, build the future with `fetch(url.to_string())` and `tasks.spawn(async move { (index, request.await) })`. Make `let mut results = vec![None; urls.len()];`, then `while let Some(joined) = tasks.join_next().await` and store each result at its index. Finally zip `urls` with `results` to build the `Outcome`s.

<!-- stage: stretch1 -->
Think of the limit as a bowl of `n` tokens. A request needs to be holding a token while it runs and must put it back when it is done, however it ends. Where does a task wait when the bowl is empty?

---

`tokio::sync::Semaphore` is that bowl. `Semaphore::new(n)` holds `n` permits, `acquire().await` waits for one, and dropping the permit returns it. Tasks need shared ownership of the semaphore, so wrap it in an `Arc`. `Semaphore::MAX_PERMITS` is the largest count it accepts, which makes a good "no limit".

---

Store `max_concurrent: usize` in `Fetcher` (defaulting to `Semaphore::MAX_PERMITS`, so you'll write `Default` by hand) and have the builder set `limit.clamp(1, Semaphore::MAX_PERMITS)`. In `fetch_all`, create `Arc::new(Semaphore::new(self.max_concurrent))`, clone the `Arc` into each task, and inside the task do `let _slot = slots.acquire().await.expect(..);` *before* awaiting the request. Spawn all the tasks up front as before; they queue on the semaphore, not in your loop.

<!-- stage: stretch2 -->
One URL may now need several calls to `fetch`, with pauses in between. That logic belongs inside the task for that URL, which means the task needs the fetch function itself and not just one future from it.

---

`tokio::time::timeout(limit, future).await` gives `Ok(output)` if the future finished in time and `Err(Elapsed)` if not, dropping the future in that case. `tokio::time::sleep` is the async pause. To call `fetch` from many tasks, put it in an `Arc`; that is why its bounds include `Send + Sync + 'static`.

---

Split the task body into two private async methods. `attempt` acquires a slot, calls `fetch(url.to_string())`, and awaits it, through `timeout` when one is set, mapping `Err(Elapsed)` to `Err(FetchError::Timeout)`. Because the permit is a local in `attempt`, it is released when `attempt` returns. The retry loop calls `attempt`; on `Err` with retries left it decrements the count, `sleep(pause).await`s, doubles `pause` and goes round again; otherwise it returns whatever it got. Each task gets a clone of the `Fetcher` so it can read the settings.

<!-- stage: stretch3 -->
You are now waiting for two different things at once: the next task to finish, or the shutdown signal. Whichever happens first decides what you do next, and you need to keep doing that in a loop.

---

`tokio::select!` waits on several futures and runs the branch of the first to complete. A future polled across loop iterations has to be pinned first: `tokio::pin!(shutdown);` then use `&mut shutdown` in the branch. `JoinSet::abort_all()` asks every task to stop; an aborted task comes out of `join_next()` as an `Err` that is not a panic.

---

Move the body of `fetch_all` into `fetch_until` and make `fetch_all` call it with `std::future::pending()`. Replace the collecting loop with `loop { tokio::select! { joined = tasks.join_next() => .., () = &mut shutdown => .. } }`. In the first branch record the result, or `break` on `None`. In the shutdown branch call `tasks.abort_all()`, then drain `join_next()` until it returns `None`, still recording any `Ok` results, and `break`. Leave unfilled slots as `None` and turn them into `Err(FetchError::Cancelled)` when building the outcomes.
