//! Serves the status page on http://127.0.0.1:8080 for the endpoints named
//! on the command line, each as `name=url`, until Ctrl-C:
//!
//! ```text
//! cargo run -- shop=http://127.0.0.1:9001/health search=http://127.0.0.1:9002/health
//! ```

use std::time::Duration;

use l9_status_page::{client, router, run, Board, Checker, Endpoint};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let endpoints: Vec<Endpoint> = std::env::args()
        .skip(1)
        .filter_map(|arg| Endpoint::parse(&arg))
        .collect();
    let board = Board::new(&endpoints);
    let shutdown = CancellationToken::new();

    let checker = Checker::new(client(Duration::from_secs(5)), endpoints)
        .every(Duration::from_secs(30))
        .max_concurrent(4)
        .stop_on(shutdown.clone())
        .spawn(board.clone());

    tokio::spawn({
        let shutdown = shutdown.clone();
        async move {
            match tokio::signal::ctrl_c().await {
                Ok(()) => {
                    println!("Stopping: finishing the requests in flight");
                    shutdown.cancel();
                }
                // Stay up: the page can still be stopped the hard way.
                Err(error) => {
                    eprintln!("Can't listen for Ctrl-C, so it won't stop the page: {error}")
                }
            }
        }
    });

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("The status page is on http://{}", listener.local_addr()?);
    run(listener, router(board), checker, shutdown).await?;
    println!("Stopped");
    Ok(())
}
