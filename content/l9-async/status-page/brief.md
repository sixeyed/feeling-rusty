Larkspur Books sells books online from a handful of small services: the shop, the basket, search, payments and mail. When one of them falls over, the first anyone hears of it is an email from a customer. Polite fetcher was written for the status page that should have told them first, and this is that page. Its crate has the types and a web service with no routes yet. Over four stages you'll ask one endpoint how it is over real HTTP, ask them all on a schedule in the background, serve the answers as JSON, and stop the whole thing without dropping a request.

**The crate.** `src/endpoint.rs` has the types and `src/board.rs` the board, both brought out in `src/lib.rs` with `pub use`. You won't need to change them:

```rust
pub struct Endpoint { pub name: String, pub url: String }
impl Endpoint {
    pub fn new(name: &str, url: &str) -> Endpoint
    pub fn parse(text: &str) -> Option<Endpoint>    // "shop=http://..." from the command line
}

#[derive(Deserialize)]
pub struct Health { pub version: String }           // what a healthy endpoint answers with

#[derive(Serialize, Deserialize)]
pub struct Check { pub name: String, pub status: Status }
pub enum Status { Unchecked, Up { version: String }, Down { problem: Problem } }
impl Status {
    pub fn is_up(&self) -> bool
}
pub enum Problem { Unreachable, TimedOut, HttpStatus(u16), BadBody }

#[derive(Clone, Default)]
pub struct Board                                    // a handle: clones share one board
impl Board {
    pub fn new(endpoints: &[Endpoint]) -> Board     // every endpoint Unchecked
    pub fn record(&self, check: Check)              // replaces that endpoint's last check
    pub fn get(&self, name: &str) -> Option<Check>  // None if it isn't on the board
    pub fn all(&self) -> Vec<Check>                 // in order of name
}
```

`src/service.rs` has `router(board: Board) -> axum::Router`, which has no routes yet, so everything gets `404 Not Found`, and `src/main.rs` serves it on port 8080 for the endpoints named on the command line. Stretch 2 fills in `router` and stretch 3 changes `main`. The rest of each stage's code is yours to write, in modules of your own (`src/client.rs`, say) brought out in `src/lib.rs` with `pub use`. The tests import everything from the crate's root.

**The crates.** `Cargo.toml` has everything the challenge needs. `reqwest` is the HTTP client, with its default features off and `json` on: that leaves out TLS, so it can only speak plain `http://`, which is all a status page on 127.0.0.1 needs, and nothing has to link OpenSSL. `axum` is the web framework from the tokio project, with `http1`, `json`, `macros` and `tokio`. tokio has `net` for `TcpListener`, `signal` for Ctrl-C, `rt-multi-thread` for `#[tokio::main]`, and `sync` and `time`. `tokio-util` brings `CancellationToken`, from Taxi rank, and `serde` its derives; `serde_json` is for the tests. That's about 85 crates, the most of any challenge so far, so the first build takes a minute or two. Until the core uses it, cargo warns "unused dependency `reqwest`", and the same for `tokio-util` until stretch 3. Leave them in.

**The tests.** This is the one challenge in the level where every test runs in real time, on real sockets. A paused clock moves time on whenever every task is waiting, and a task waiting for a socket counts as waiting, so reqwest's timeout would fire before a server had the chance to answer. Every test that needs a server starts its own on `127.0.0.1:0`, a port the system picks, so nothing leaves the machine. The endpoints your code checks are fakes, from `Fakes` in `tests/common/mod.rs`, a small axum server where the path says how each behaves: `/up/2.4.1` answers `200 OK` with `{"version": "2.4.1", "uptime_secs": 86400}`, `/answers/503` answers with that status and the same healthy body, `/silent` never answers at all, and `/held/...` waits until the test opens a gate. It counts the requests to each path. Real waits are tens of milliseconds, and anything that could wait for ever is cut off after two seconds with "still waiting after 2 seconds for ...", saying what it was waiting for; a correct answer takes a fraction of that. Every test runs on `#[tokio::test]`'s one thread, and nothing depends on it.

<!-- stage: core -->
Ask one endpoint how it is.

**An HTTP client.** A `reqwest::Client` makes requests and keeps the connections it opened for the next one. It holds them behind an `Arc` already, so build one and clone it wherever it's needed, rather than one per request. `Client::builder()` gives a `ClientBuilder` with a method for each setting, and `build()` gives back a `Result<Client, reqwest::Error>`, since it can fail to set up TLS or read the system's settings. A request is built from the client, sent, and awaited:

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct Forecast {
    summary: String,
}

let weather = reqwest::Client::new();
let response = weather.get("http://127.0.0.1:7000/forecast").send().await?;  // Result<Response, reqwest::Error>
println!("{}", response.status());                                         // 200 OK
let forecast: Forecast = response.json().await?;                           // the body, read as JSON
```

`send` only gives an `Err` when no answer came at all. A server that answers `503 Service Unavailable` has still answered, so that's an `Ok(response)`, and its body might be anything. `response.error_for_status()` turns a status of 400 or more into an `Err`, and passes anything else through. `json::<T>()` reads the whole body and deserializes it, and gives an `Err` if it isn't a `T`; fields the struct doesn't have are ignored. A `reqwest::Error` says what went wrong: `status()` is `Some(code)` for an error from `error_for_status`, `is_timeout()` says the client's time limit ran out, `is_decode()` that the body wasn't the JSON asked for, and `is_connect()` that no connection could be made.

Write:

```rust
pub fn client(timeout: Duration) -> reqwest::Client
pub async fn check(client: &reqwest::Client, endpoint: &Endpoint) -> Check
```

`Duration` is `std::time::Duration`.

- `client` builds a client that gives up on any request that hasn't finished within `timeout`, with `ClientBuilder::timeout`, and that never uses a proxy, with `ClientBuilder::no_proxy`. A status page asks each service directly. reqwest otherwise sends requests through any proxy named in `HTTP_PROXY`, `http_proxy` or `ALL_PROXY` in your environment, and doesn't count `NO_PROXY=localhost` as covering 127.0.0.1, so on a machine with a proxy set the tests would fail. Without a proxy set you won't see a difference, but leave it in.
- `check` asks the endpoint's `url` how it is, and gives back a `Check` with the endpoint's `name`. It never fails: every way an endpoint can let you down is a `Status::Down` with its `Problem`.
- `Up { version }` when the endpoint answers with a status below 400 and a body that reads as `Health`.
- `Down { problem: HttpStatus(code) }` when it answers 400 or more, whatever its body says. A service in maintenance answers 503 with its usual body.
- `Down { problem: BadBody }` when it answers below 400 but the body isn't `Health`: a web page, or JSON with no `version`.
- `Down { problem: TimedOut }` when the client's time limit ran out.
- `Down { problem: Unreachable }` when no connection could be made, and for anything else.

```rust
let found = check(&client(Duration::from_secs(5)), &Endpoint::new("shop", "http://127.0.0.1:9001/health")).await;
assert_eq!(found.status, Status::Up { version: "2.4.1".to_string() });
```

Until both exist the tests stop with **E0432** "unresolved imports `l9_status_page::check`, `l9_status_page::client`". The tests check `client`'s timeout on a request of their own too, so the time limit has to be on the client, not round the request in `check`.

<!-- stage: stretch1 -->
Checking an endpoint when someone asks is too late. Check them all, in the background, every so often, and keep the latest results where the page can read them.

**A timer that repeats.** `tokio::time::interval(period)` gives an `Interval`, and `tick().await` waits for its next tick. The first tick completes at once, and each one after that comes `period` after the one before, however long the work in between took. Here's the town hall clock:

```rust
use tokio::time::{interval, Duration};

let mut hours = interval(Duration::from_secs(3600));
loop {
    hours.tick().await;       // the first one at once, then every hour
    ring_the_bell().await;
}
```

If the work takes longer than a period, the ticks it missed come all at once by default, to catch up. `hours.set_missed_tick_behavior(MissedTickBehavior::Delay)` waits a whole period after a late tick instead; `MissedTickBehavior` is in `tokio::time`.

Write a `Checker`, built the way Polite fetcher's `Fetcher` was, with fields of your choosing:

```rust
pub struct Checker

impl Checker {
    pub fn new(client: reqwest::Client, endpoints: Vec<Endpoint>) -> Checker
    pub fn every(self, interval: Duration) -> Checker
    pub fn max_concurrent(self, limit: usize) -> Checker
    pub async fn check_all(&self, board: &Board)
    pub fn spawn(self, board: Board) -> JoinHandle<()>      // tokio::task::JoinHandle
}
```

- `new` checks every 30 seconds, with no limit on how many checks run at once.
- `check_all` checks every endpoint once, all at the same time but with no more than `max_concurrent` in flight, with the semaphore from Polite fetcher. It records each check on the board the moment it comes in, not when the round is over, and returns once every one is recorded.
- `spawn` starts a task of its own that calls `check_all` at once, then again every `every`, for as long as the task lives, and gives back its `JoinHandle`. The tests end it with the handle's `abort()`, which is to one task what `abort_all` was to Launderette's `JoinSet`.

```rust
let checker = Checker::new(client(Duration::from_secs(5)), endpoints)
    .every(Duration::from_secs(30))
    .max_concurrent(4)
    .spawn(board.clone());
```

The board is a handle, so a clone of it in each task records on the one board. A check that borrows `self` inside a spawned task stops with **E0521** "borrowed data escapes outside of method", as in Polite fetcher: each task owns what it uses.

The tests count the checks in flight at a gate the test holds closed, so they see the limit but not how you keep it. They also check that one slow endpoint holds one slot and not the whole round, which rules out checking in fixed batches. A pool of worker tasks would still pass them; this stage is about using the semaphore again in a new place, so use one.

<!-- stage: stretch2 -->
Now the page itself. Fill in `router` in `src/service.rs`.

**A web service with axum.** A `Router` maps each path and method to a *handler*, an `async fn`. A handler's arguments are *extractors*, which pull what it needs out of the request: `State<T>` is the router's shared state and `Path<T>` is the part of the path in braces. What it returns is anything that implements `IntoResponse`: a `String`, a `StatusCode`, `Json(value)` for any `value` that's `Serialize`, a tuple `(StatusCode, body)` to set the status of a body, and a `Result` whose `Ok` and `Err` are both one of those. Here's a bakery's:

```rust
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};

async fn loaves(State(bakery): State<Bakery>) -> Json<Vec<Loaf>> {
    Json(bakery.on_the_shelf())
}

async fn loaf(State(bakery): State<Bakery>, Path(name): Path<String>) -> Result<Json<Loaf>, StatusCode> {
    bakery.find(&name).map(Json).ok_or(StatusCode::NOT_FOUND)
}

let app: Router = Router::new()
    .route("/loaves", get(loaves))
    .route("/loaves/{name}", get(loaf))
    .with_state(bakery);
```

`with_state` hands every handler a clone of the state, so the state must be `Clone`, and a handle like `Board` is just right: every clone sees the same board. A path segment in braces, `{name}`, is a capture. axum before 0.8 wrote `:name`, and 0.8 panics when the router is built: "Path segments must not start with `:`. For capture groups, use `{capture}`." A handler whose arguments or return type axum can't use stops the build with **E0277** "the trait bound `fn(...) {loaves}: Handler<_, _>` is not satisfied"; put `#[axum::debug_handler]` on the handler for a message that says which part is wrong.

The routes:

- `GET /status` answers `200 OK` with every endpoint's check, as a JSON list in order of name.
- `GET /status/{name}` answers with that endpoint's check as JSON: `200 OK` if it's up, and `503 Service Unavailable` if it's down or hasn't been checked yet, so a monitor that only reads status codes can watch one service.
- `GET /status/{name}` for a name that isn't on the board answers `404 Not Found`, with any body you like.

A check comes out as the derives in `src/endpoint.rs` write it: `{"name": "shop", "status": {"state": "up", "version": "2.4.1"}}`. The tests serve your router on a port of their own with `axum::serve(listener, app)`, as `main` does, read the answers into `Check` with `json`, and look for a `Content-Type` of `application/json`. They record new checks on the board after the page has started and expect to see them.

<!-- stage: stretch3 -->
Last, stopping. Today `main` runs until it's killed, and a request in flight when that happens never gets its answer. Stop on Ctrl-C instead, finish every request in flight, stop the checker, and only then return.

**Graceful shutdown.** `axum::serve(listener, app)` gives a future that serves until it's dropped. `.with_graceful_shutdown(signal)` on it takes a second future, `Send + 'static`, that completes when it's time to stop. When it does, axum stops taking new connections and closes the listener, tells each open connection to finish the request it's on and then close, and the serve future completes once the last connection has closed. Dropping the serve future, by losing a `select!` say, is no substitute: it stops taking connections, but each open one carries on in a task of its own, and nobody waits for them. When `main` returns, the runtime stops those tasks wherever they are.

Add to `Checker`, and write `run`:

```rust
impl Checker {
    pub fn stop_on(self, stop: CancellationToken) -> Checker
}

pub async fn run(
    listener: tokio::net::TcpListener,
    app: axum::Router,
    checker: JoinHandle<()>,
    shutdown: CancellationToken,
) -> std::io::Result<()>
```

- Once `stop` is cancelled, the checker's task ends: at once, even in the middle of a round, dropping any check in flight, and with nothing left behind that's still checking. A check spawned with `tokio::spawn` and only remembered by its `JoinHandle` carries on when the handle is dropped, so the tests watch the check in flight itself, and expect its connection to be dropped once the task has ended. A `Checker` without `stop_on` behaves as before.
- `run` serves `app` on `listener` until `shutdown` is cancelled. Then it lets every request in flight finish, waits for the `checker` task to end, and returns `Ok(())`. It returns only once both have stopped. If the checker's task panicked, return an `Err`, not a panic of `run`'s own; `std::io::Error::other(error)` makes one from a `JoinError`. If the test for that fails, its output also shows the checker's panic message, `the checker fell over on its way out`; that panic is the test's own, and expected.
- Change `main` to build the checker with `stop_on`, cancel the token from a task of its own when `tokio::signal::ctrl_c().await` completes, and call `run`.

`run` takes the checker's task rather than a `Checker`, so it waits for whatever it's given: the tests hand it a task that takes a moment to stop. They also give it a router with a route of their own, `/slow`, that answers only when the test says so, and check the order things happen in: that request is answered before `run` returns, and once `run` has returned, nothing at the address takes connections.

`shutdown.cancelled()` borrows the token, and `with_graceful_shutdown` needs a future that owns everything it uses, so passing it stops with **E0597** "`shutdown` does not live long enough", "argument requires that `shutdown` is borrowed for `'static`". `cancelled_owned()` takes the token by value, and gives a future that owns it; call it on a clone if `run` needs the token again afterwards.

The tests check `run` and the checker, which is everything `main` does, but no test runs `main` itself: it's taught, not checked. Try it with `cargo run`, open http://127.0.0.1:8080/status, and press Ctrl-C.
