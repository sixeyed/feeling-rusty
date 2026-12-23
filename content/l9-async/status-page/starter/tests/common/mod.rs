#![allow(dead_code)]

//! Helpers for the tests. Everything here runs in real time on real sockets,
//! all on 127.0.0.1, so every wait is short and every wait that could last
//! for ever is cut off after two seconds.

use std::collections::HashMap;
use std::future::Future;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::{StatusCode, Uri};
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use axum::{Json, Router};
use l9_status_page::Endpoint;
use serde_json::json;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::time::{sleep, timeout, Instant};

/// `n` milliseconds.
pub fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// `n` seconds.
pub fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// Awaits `future`, and fails the test if it hasn't finished within two
/// seconds. Only something that waits for ever takes that long here.
pub async fn within_two_seconds<F: Future>(waiting_for: &str, future: F) -> F::Output {
    match timeout(secs(2), future).await {
        Ok(output) => output,
        Err(_) => panic!("still waiting after 2 seconds for {waiting_for}"),
    }
}

/// Waits until `done` says yes, looking every 10ms, and fails the test if it
/// still says no after two seconds.
pub async fn eventually(waiting_for: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + secs(2);
    while !done() {
        if Instant::now() > deadline {
            panic!("still waiting after 2 seconds for {waiting_for}");
        }
        sleep(ms(10)).await;
    }
}

/// The tests' own HTTP client, for asking the status page questions.
pub fn http() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(secs(5))
        .no_proxy()
        .build()
        .expect("a plain HTTP client always builds")
}

/// Serves `app` on a port of its own on 127.0.0.1, for the rest of the test,
/// and gives back its address.
pub async fn serve_app(app: Router) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("can bind a port on 127.0.0.1");
    let address = listener
        .local_addr()
        .expect("a bound listener has an address");
    tokio::spawn(async move { axum::serve(listener, app).await });
    address
}

/// An endpoint at an address where nothing is listening: the port was bound
/// and let go again.
pub fn nobody_listening(name: &str) -> Endpoint {
    let listener =
        std::net::TcpListener::bind("127.0.0.1:0").expect("can bind a port on 127.0.0.1");
    let address = listener
        .local_addr()
        .expect("a bound listener has an address");
    drop(listener);
    Endpoint::new(name, &format!("http://{address}/health"))
}

/// A server of fake endpoints on 127.0.0.1, for the code under test to
/// check. Each path behaves in its own way:
///
/// - `/up/2.4.1` answers `200 OK` with `{"version": "2.4.1", ...}`.
/// - `/answers/503` answers with that status, and the same healthy body.
/// - `/not-json` answers `200 OK` with a web page; `/wrong-json` with JSON
///   that has no `version`.
/// - `/silent` never answers at all.
/// - `/held/...` answers like `/up/1.0.0`, but only once the test opens the
///   gate, with [`Fakes::open_gate`].
/// - `/flaky` is up, or answers `503`, as the test sets with
///   [`Fakes::set_up`].
///
/// Any other path answers `404 Not Found`, with an empty body. The server
/// counts the requests to each path, and how many `/held` requests are in
/// flight.
#[derive(Clone)]
pub struct Fakes {
    address: SocketAddr,
    state: Arc<FakeState>,
}

struct FakeState {
    hits: Mutex<HashMap<String, usize>>,
    in_flight: AtomicUsize,
    most_in_flight: AtomicUsize,
    gate: watch::Sender<bool>,
    up: AtomicBool,
}

impl Fakes {
    /// Starts the fake endpoints on a port of their own.
    pub async fn start() -> Fakes {
        let state = Arc::new(FakeState {
            hits: Mutex::new(HashMap::new()),
            in_flight: AtomicUsize::new(0),
            most_in_flight: AtomicUsize::new(0),
            gate: watch::Sender::new(false),
            up: AtomicBool::new(true),
        });
        let app = Router::new()
            .route("/up/{version}", get(up))
            .route("/answers/{code}", get(answers))
            .route("/not-json", get(not_json))
            .route("/wrong-json", get(wrong_json))
            .route("/silent", get(silent))
            .route("/held/{name}", get(held))
            .route("/flaky", get(flaky))
            .fallback(nothing_here)
            .with_state(Arc::clone(&state));
        let address = serve_app(app).await;
        Fakes { address, state }
    }

    /// The endpoint called `name` at `path` on this server.
    pub fn endpoint(&self, name: &str, path: &str) -> Endpoint {
        Endpoint::new(name, &format!("http://{}{path}", self.address))
    }

    /// How many requests have come in for `path`.
    pub fn hits(&self, path: &str) -> usize {
        let hits = self.state.hits.lock().unwrap();
        hits.get(path).copied().unwrap_or(0)
    }

    /// How many requests have come in, for every path.
    pub fn total_hits(&self) -> usize {
        self.state.hits.lock().unwrap().values().sum()
    }

    /// How many `/held` requests are waiting at the gate right now.
    pub fn in_flight(&self) -> usize {
        self.state.in_flight.load(Ordering::SeqCst)
    }

    /// The most `/held` requests that were ever in flight at once.
    pub fn most_in_flight(&self) -> usize {
        self.state.most_in_flight.load(Ordering::SeqCst)
    }

    /// Lets every `/held` request through, now and from now on.
    pub fn open_gate(&self) {
        self.state.gate.send_replace(true);
    }

    /// Sets whether `/flaky` is up.
    pub fn set_up(&self, up: bool) {
        self.state.up.store(up, Ordering::SeqCst);
    }
}

impl FakeState {
    fn hit(&self, uri: &Uri) {
        let mut hits = self.hits.lock().unwrap();
        *hits.entry(uri.path().to_string()).or_default() += 1;
    }
}

fn healthy(version: &str) -> Json<serde_json::Value> {
    Json(json!({ "version": version, "uptime_secs": 86_400 }))
}

async fn up(
    State(state): State<Arc<FakeState>>,
    uri: Uri,
    Path(version): Path<String>,
) -> Json<serde_json::Value> {
    state.hit(&uri);
    healthy(&version)
}

async fn answers(
    State(state): State<Arc<FakeState>>,
    uri: Uri,
    Path(code): Path<u16>,
) -> impl IntoResponse {
    state.hit(&uri);
    let code = StatusCode::from_u16(code).expect("the tests ask for real status codes");
    (code, healthy("2.4.1"))
}

async fn not_json(State(state): State<Arc<FakeState>>, uri: Uri) -> Html<&'static str> {
    state.hit(&uri);
    Html("<h1>It works!</h1>")
}

async fn wrong_json(State(state): State<Arc<FakeState>>, uri: Uri) -> Json<serde_json::Value> {
    state.hit(&uri);
    Json(json!({ "healthy": true }))
}

async fn silent(State(state): State<Arc<FakeState>>, uri: Uri) -> &'static str {
    state.hit(&uri);
    std::future::pending().await
}

/// Counts a `/held` request in flight for as long as it lives.
struct InFlight(Arc<FakeState>);

impl InFlight {
    fn new(state: &Arc<FakeState>) -> InFlight {
        let now = state.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        state.most_in_flight.fetch_max(now, Ordering::SeqCst);
        InFlight(Arc::clone(state))
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        self.0.in_flight.fetch_sub(1, Ordering::SeqCst);
    }
}

async fn held(State(state): State<Arc<FakeState>>, uri: Uri) -> Json<serde_json::Value> {
    state.hit(&uri);
    let _in_flight = InFlight::new(&state);
    let mut gate = state.gate.subscribe();
    gate.wait_for(|open| *open)
        .await
        .expect("the gate lives as long as the server");
    healthy("1.0.0")
}

async fn flaky(State(state): State<Arc<FakeState>>, uri: Uri) -> impl IntoResponse {
    state.hit(&uri);
    let code = if state.up.load(Ordering::SeqCst) {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (code, healthy("3.0.0"))
}

async fn nothing_here(State(state): State<Arc<FakeState>>, uri: Uri) -> StatusCode {
    state.hit(&uri);
    StatusCode::NOT_FOUND
}
