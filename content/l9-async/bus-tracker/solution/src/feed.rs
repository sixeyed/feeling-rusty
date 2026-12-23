//! Positions from any source, through a trait.

use std::future::Future;

use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::{Board, Position};

/// Anything that hands out positions one at a time.
pub trait Feed {
    /// Waits for the next position, and gives `None` once the feed has no
    /// more. The future it gives back is `Send`, so a tracker over any feed
    /// can run on a task of its own.
    fn next_position(&mut self) -> impl Future<Output = Option<Position>> + Send;
}

/// A depot's channel is a feed.
impl Feed for mpsc::Receiver<Position> {
    async fn next_position(&mut self) -> Option<Position> {
        self.recv().await
    }
}

/// Builds a board from `feed` until it has no more positions.
pub async fn track_feed<F: Feed>(mut feed: F) -> Board {
    let mut board = Board::new();
    while let Some(position) = feed.next_position().await {
        board.record(position);
    }
    board
}

/// Tracks `feed` on a task of its own, which starts at once.
pub fn spawn_tracker<F>(feed: F) -> JoinHandle<Board>
where
    F: Feed + Send + 'static,
{
    tokio::spawn(track_feed(feed))
}
