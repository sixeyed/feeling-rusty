//! Which route each bus is running, looked up several at a time.

use std::future::Future;

// futures' StreamExt, not tokio-stream's: only this one has
// `buffer_unordered`, and with both in scope `map` would be ambiguous.
use futures::{Stream, StreamExt};

use crate::Position;

/// A position with the route the bus was running when it reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sighting {
    /// The bus's report.
    pub position: Position,
    /// The route it's running, such as "72".
    pub route: String,
}

/// Looks up the route of every bus in `positions` with `lookup`, running at
/// most `limit` lookups at once, and gives back each sighting as soon as its
/// lookup finishes.
///
/// `limit` must be at least 1.
pub fn with_routes<S, F, Fut>(
    positions: S,
    mut lookup: F,
    limit: usize,
) -> impl Stream<Item = Sighting> + Unpin
where
    S: Stream<Item = Position> + Unpin,
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = String>,
{
    positions
        .map(move |position| {
            let route = lookup(position.bus);
            async move {
                Sighting {
                    route: route.await,
                    position,
                }
            }
        })
        .buffer_unordered(limit)
}
