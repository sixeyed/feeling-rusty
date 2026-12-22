//! The status page itself: a web service that shows the board.

use axum::Router;

use crate::Board;

/// The status page's routes. There are none yet, so every request gets
/// `404 Not Found`.
pub fn router(_board: Board) -> Router {
    Router::new()
}
