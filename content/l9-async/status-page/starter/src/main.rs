//! Serves the status page on http://127.0.0.1:8080 for the endpoints named
//! on the command line, each as `name=url`:
//!
//! ```text
//! cargo run -- shop=http://127.0.0.1:9001/health search=http://127.0.0.1:9002/health
//! ```

use l9_status_page::{router, Board, Endpoint};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let endpoints: Vec<Endpoint> = std::env::args()
        .skip(1)
        .filter_map(|arg| Endpoint::parse(&arg))
        .collect();
    let board = Board::new(&endpoints);

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("The status page is on http://{}", listener.local_addr()?);
    axum::serve(listener, router(board)).await
}
