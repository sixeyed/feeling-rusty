<!-- stage: core -->
A request can let you down in two ways: no answer at all, or an answer that isn't the one you wanted. Sort the brief's problems into those two. Where does a 503 with a perfectly healthy body go, and what has to happen before the body is read for it to land there?

---

`ClientBuilder::timeout` for the time limit, `Response::error_for_status` for the status, and `Response::json` for the body. `send`, `error_for_status` and `json` all fail with the same `reqwest::Error`, and `?` converts an error through `From`, so an `impl From<reqwest::Error> for Problem` lets one function use `?` all the way through.

---

Give the request a helper of its own that returns `Result<Health, Problem>`, so `check` only has to turn that into a `Status` and add the name. The thinking goes into the `From` impl: each of the brief's questions to a `reqwest::Error` picks out one `Problem`, and the order you ask them in matters only for an error that could answer yes to two.

<!-- stage: stretch1 -->
There are two jobs here: one round of checks with a limit, and something that starts a round on a schedule. Get `check_all` passing first, since `spawn` is a loop around it. Then think about what each spawned task has to own.

---

An `Arc<Semaphore>` shared by the round's tasks, with a permit held for the length of one check, and a `JoinSet` drained with `join_next` to know when the round is over. `tokio::time::interval` for the schedule. `Client`, `Board` and `Endpoint` are all cheap to clone, which is how a task comes to own them.

---

In `check_all`, the recording happens inside each task rather than after the set is drained, and the permit lives exactly as long as the check. In `spawn`, the `async move` block owns `self` and the board, so the loop inside it can lend them to `check_all` on every round.

<!-- stage: stretch2 -->
Three kinds of answer from two routes. Which of them need the board, which need the name from the path, and which status code goes with each?

---

`State<Board>` and `Path<String>` as the handlers' arguments, `Json` for the body, and a tuple of `StatusCode` and `Json<Check>` to answer 503 with a body. A `Result` lets one handler give either a check or a 404.

---

One handler per route, joined up in `router` with `route` and given the board with `with_state`. The work is in the handler for `/status/{name}`: `Board::get` settles whether it's a 404, and `Status::is_up` which code goes out with the check.

<!-- stage: stretch3 -->
Two things have to stop when the token is cancelled, and `run` mustn't return before either has. What is the checker's loop waiting on at any moment, and what would it take for a cancel to cut in on that?

---

A `select!` with a branch for `stop.cancelled()`, from Taxi rank, raced against the round and the wait for it. `with_graceful_shutdown`, given `cancelled_owned()`, for the server. Awaiting a `JoinHandle` waits for its task to end.

---

In `spawn`, the body of the loop becomes the side of the race that loses to the token, so dropping it drops the round, its `JoinSet` and every check in it. In `run`, nothing is served unless the serve future is being awaited, so it's the one `run` waits on while the page is up, and the checker's handle comes after.
