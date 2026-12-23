//! Reading positions as they arrive, one at a time.

use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::{Stream, StreamExt};

use crate::{Board, Position};

/// The positions a depot sends down `feed`, as a stream that ends when the
/// depot closes the channel.
pub fn positions(feed: mpsc::Receiver<Position>) -> impl Stream<Item = Position> + Unpin {
    ReceiverStream::new(feed)
}

/// Builds a board from `positions` as they arrive, and gives it back once
/// the stream ends.
pub async fn track<S>(mut positions: S) -> Board
where
    S: Stream<Item = Position> + Unpin,
{
    let mut board = Board::new();
    while let Some(position) = positions.next().await {
        board.record(position);
    }
    board
}

/// Reads `positions` until bus `bus` reports, and gives back that report.
/// Gives `None` if the stream ends first.
pub async fn first_sighting<S>(mut positions: S, bus: u32) -> Option<Position>
where
    S: Stream<Item = Position> + Unpin,
{
    while let Some(position) = positions.next().await {
        if position.bus == bus {
            return Some(position);
        }
    }
    None
}
