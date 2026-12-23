<!-- stage: core -->
Put the request in a helper that can use `?` all the way through, and let `check` turn its answer into a `Status`:

```rust
pub fn client(timeout: Duration) -> Client {
    Client::builder()
        .timeout(timeout)
        .no_proxy()
        .build()
        .expect("a client with no TLS has nothing to fail on")
}

pub async fn check(client: &Client, endpoint: &Endpoint) -> Check {
    let status = match health(client, &endpoint.url).await {
        Ok(health) => Status::Up {
            version: health.version,
        },
        Err(problem) => Status::Down { problem },
    };
    Check {
        name: endpoint.name.clone(),
        status,
    }
}

async fn health(client: &Client, url: &str) -> Result<Health, Problem> {
    let response = client.get(url).send().await?.error_for_status()?;
    Ok(response.json::<Health>().await?)
}

impl From<reqwest::Error> for Problem {
    fn from(error: reqwest::Error) -> Problem {
        if let Some(status) = error.status() {
            Problem::HttpStatus(status.as_u16())
        } else if error.is_timeout() {
            Problem::TimedOut
        } else if error.is_decode() {
            Problem::BadBody
        } else {
            Problem::Unreachable
        }
    }
}
```

The lesson of the stage is the line in `health`. To HTTP, a 503 is an answer like any other, so `send` gives `Ok` and only the status says something is wrong. Skip `error_for_status` and the maintenance page's healthy body reads as `Up`, while a 404 with an empty body comes out as `BadBody`, which is true but not much help to whoever's on call. Checking `response.status().is_success()` yourself does the same job; `error_for_status` just puts the answer in the error type you're already handling.

`?` does the rest. Each of the three calls fails with a `reqwest::Error`, and the `From` impl turns it into a `Problem` on the way out. Only an error that came from `error_for_status` has a `status()`, so it goes first.

The client's timeout covers the whole request, from connecting until the body has been read. `tokio::time::timeout` round `send` would also stop a request that never answers, but only that one call: a body that trickles in slowly would get past it, and every caller would have to remember it. On the client, every request made with it has the limit. `ClientBuilder` also has `connect_timeout` and `read_timeout`, for a limit on one part of a request.

`no_proxy` is there because reqwest reads `HTTP_PROXY`, `http_proxy` and `ALL_PROXY` from the environment even with its default features off, and a status page that asks a proxy how a service is finds out how the proxy is.

`Client::new()` in `check` would work, and would throw away a pool of open connections on every call. Build one client and pass it round; cloning it is cloning an `Arc`.

<!-- stage: stretch1 -->
`check_all` is Polite fetcher's semaphore on a new job, and `spawn` is an interval round it:

```rust
pub async fn check_all(&self, board: &Board) {
    let slots = Arc::new(Semaphore::new(self.max_concurrent));
    let mut checks = JoinSet::new();
    for endpoint in self.endpoints.iter() {
        let endpoint = endpoint.clone();
        let client = self.client.clone();
        let board = board.clone();
        let slots = Arc::clone(&slots);
        checks.spawn(async move {
            let _slot = slots
                .acquire()
                .await
                .expect("the semaphore is never closed");
            board.record(check(&client, &endpoint).await);
        });
    }
    while let Some(done) = checks.join_next().await {
        if let Err(error) = done {
            if error.is_panic() {
                std::panic::resume_unwind(error.into_panic());
            }
        }
    }
}

pub fn spawn(self, board: Board) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut rounds = interval(self.every);
        rounds.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            rounds.tick().await;
            self.check_all(&board).await;
        }
    })
}
```

The `Checker` keeps its settings as fields, `Semaphore::MAX_PERMITS` standing for "no limit", and `max_concurrent` clamps the limit between 1 and that, as Polite fetcher's did.

Every check is spawned at once and queues for a permit inside its task, so a slow endpoint holds one slot and the next check starts the moment any slot is free. Each task records its own check, which is what puts a quick endpoint's result on the board while a slow one is still in flight. Collecting the checks from `join_next` and recording them there would work too; collecting them into a `Vec` and recording after the loop wouldn't, since a page would show nothing new until the slowest endpoint gave up.

`spawn` takes `self` by value, so the `async move` block owns the checker and the board, and the task is `'static`. Inside, `self.check_all(&board)` only borrows what the block owns.

`interval` keeps the beat: a round that starts at 0 and takes 4 seconds of a 30-second period is followed by one at 30. `sleep(self.every)` after each round would drift by the length of the round, and sleeping first would leave the page blank for the first 30 seconds. `Delay` matters when a round overruns, say every endpoint timing out: the default, `Burst`, would start the rounds it missed one after another to catch up.

The board's lock is a `std::sync::RwLock`, and it's fine here for the reason Car wash gave: it's never held across an `.await`.

<!-- stage: stretch2 -->
Two handlers and two routes:

```rust
pub fn router(board: Board) -> Router {
    Router::new()
        .route("/status", get(every_check))
        .route("/status/{name}", get(one_check))
        .with_state(board)
}

async fn every_check(State(board): State<Board>) -> Json<Vec<Check>> {
    Json(board.all())
}

async fn one_check(
    State(board): State<Board>,
    Path(name): Path<String>,
) -> Result<(StatusCode, Json<Check>), (StatusCode, String)> {
    let check = board
        .get(&name)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("no endpoint called {name}")))?;
    let code = if check.status.is_up() {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    Ok((code, Json(check)))
}
```

A handler is an ordinary `async fn`; axum's `Handler` trait is implemented for any function whose arguments are all extractors and whose output is `IntoResponse`, which is why the error for a wrong one names the trait rather than the argument. `State` and `Path` both read only the request's head, so they can come in either order. An extractor that reads the body, such as `Json` as an argument, has to be the last.

`Router<S>` is a router still missing a state of type `S`. `.route(..)` with handlers that take `State<Board>` makes it a `Router<Board>`, and `with_state(board)` supplies the board and gives a `Router<()>`, which is what `Router` alone means and what `axum::serve` takes. Each request's handler gets a clone of the state, so the state should be cheap to clone and share what matters: a `Board` is an `Arc`. A router built from a copy of the checks, `board.all()` taken once in `router`, would serve the board as it was when the page started, and the test that records checks afterwards sees exactly that.

`Json(value)` serializes `value` and sets `Content-Type: application/json`. Building the text with `serde_json::to_string` and returning a `String` gives the same body as `text/plain`, and a client that checks the type, as the tests do, won't read it. A tuple `(StatusCode, body)` sets the status and keeps the body's headers, and a `Result` whose two sides are both responses lets `?` give the 404. The error side could be a bare `StatusCode`; a sentence costs nothing and helps whoever mistyped the name.

Paths with no route, such as `/health`, get axum's own `404 Not Found`, and a `POST` to `/status` gets `405 Method Not Allowed`.

<!-- stage: stretch3 -->
The checker races each round against its token, and `run` waits for the server and then the checker:

```rust
pub fn stop_on(mut self, stop: CancellationToken) -> Checker {
    self.stop = stop;
    self
}

pub fn spawn(self, board: Board) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut rounds = interval(self.every);
        rounds.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                () = self.stop.cancelled() => break,
                () = async {
                    rounds.tick().await;
                    self.check_all(&board).await;
                } => {}
            }
        }
    })
}

pub async fn run(
    listener: TcpListener,
    app: Router,
    checker: JoinHandle<()>,
    shutdown: CancellationToken,
) -> io::Result<()> {
    let served = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown.clone().cancelled_owned())
        .await;
    // Whatever stopped the server, the checker stops with it.
    shutdown.cancel();
    let checked = checker.await;
    served?;
    checked.map_err(io::Error::other)
}
```

`new` gives the checker a token of its own that nobody cancels, so a checker without `stop_on` runs until it's aborted, as before. When the token wins the race, `select!` drops the round's future, and with it the `JoinSet`, which aborts every check still in it. That's why the round keeps its checks in a `JoinSet`: a `Vec` of `JoinHandle`s from `tokio::spawn` passes every earlier test, but dropping a handle detaches its task, so the checks carry on after the checker has stopped, and the test that watches the held check sees its connection stay open. A check between rounds is the easy case; checking `is_cancelled()` once per loop passes that and fails the test where the token is cancelled while a check waits a minute for an answer. `self.stop.run_until_cancelled(..)`, from `tokio-util`, is the same race in one call.

`run` awaits the server first because nothing is served while it waits on anything else. `with_graceful_shutdown` is axum's whole lesson here: when the signal completes it closes the listener, asks each connection to finish its request and close (an idle connection closes at once), and completes only when the last one has. It has no deadline of its own, so a request that never ends holds `run` up for ever; a real service puts a `tokio::time::timeout` round that wait. A checker's panic comes back from its handle as a `JoinError`, which `run` passes on as an error rather than unwrapping. Cancelling the token after the server is done covers a server that stopped for some other reason.

In `main`, the Ctrl-C task is a few lines, and in a container you'd listen for `SIGTERM` as well, with `tokio::signal::unix`, since that's what `docker stop` sends. `shutdown.child_token()` for the checker would let something stop the checker alone, as Taxi rank's customers could cancel one booking. Whichever, `main` returns only after `run` has, so the runtime is dropped with nothing left mid-request.
