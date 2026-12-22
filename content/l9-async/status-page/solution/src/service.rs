//! The status page itself: a web service that shows the board.

use std::io;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use crate::{Board, Check};

/// The status page's routes: `GET /status` for every endpoint, and
/// `GET /status/{name}` for one.
pub fn router(board: Board) -> Router {
    Router::new()
        .route("/status", get(every_check))
        .route("/status/{name}", get(one_check))
        .with_state(board)
}

/// Every endpoint's latest check, in order of name.
async fn every_check(State(board): State<Board>) -> Json<Vec<Check>> {
    Json(board.all())
}

/// One endpoint's latest check: `200 OK` if it's up, `503 Service
/// Unavailable` if it isn't, and `404 Not Found` if there's no such endpoint.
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

/// Serves `app` on `listener` until `shutdown` is cancelled, then lets the
/// requests in flight finish, waits for the `checker` task to end, and
/// returns.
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
