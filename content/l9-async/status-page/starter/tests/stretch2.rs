mod common;

use std::net::SocketAddr;

use common::{http, serve_app, within_five_seconds};
use l9_status_page::{router, Board, Check, Endpoint, Problem, Status};
use reqwest::StatusCode;

fn up(name: &str, version: &str) -> Check {
    Check {
        name: name.to_string(),
        status: Status::Up {
            version: version.to_string(),
        },
    }
}

fn down(name: &str, problem: Problem) -> Check {
    Check {
        name: name.to_string(),
        status: Status::Down { problem },
    }
}

fn unchecked(name: &str) -> Check {
    Check {
        name: name.to_string(),
        status: Status::Unchecked,
    }
}

/// A board of four endpoints, as a checker might have left it: shop up,
/// basket answering 503, search timed out, and mail not checked yet.
fn board() -> Board {
    let endpoints: Vec<Endpoint> = ["shop", "basket", "search", "mail"]
        .iter()
        .map(|name| Endpoint::new(name, &format!("http://{name}.internal/health")))
        .collect();
    let board = Board::new(&endpoints);
    board.record(up("shop", "2.4.1"));
    board.record(down("basket", Problem::HttpStatus(503)));
    board.record(down("search", Problem::TimedOut));
    board
}

/// Asks the status page at `address` for `path`.
async fn get(address: SocketAddr, path: &str) -> reqwest::Response {
    within_five_seconds(
        &format!("the status page to answer GET {path}"),
        http().get(format!("http://{address}{path}")).send(),
    )
    .await
    .unwrap_or_else(|error| panic!("GET {path} failed: {error}"))
}

#[tokio::test]
async fn status_lists_every_endpoint_in_order_of_name() {
    let address = serve_app(router(board())).await;

    let response = get(address, "/status").await;

    assert_eq!(response.status(), StatusCode::OK, "GET /status");
    let checks: Vec<Check> = response.json().await.expect("a JSON list of checks");
    assert_eq!(
        checks,
        vec![
            down("basket", Problem::HttpStatus(503)),
            unchecked("mail"),
            down("search", Problem::TimedOut),
            up("shop", "2.4.1"),
        ]
    );
}

#[tokio::test]
async fn an_endpoint_that_is_up_answers_200_with_its_check() {
    let address = serve_app(router(board())).await;

    let response = get(address, "/status/shop").await;

    assert_eq!(response.status(), StatusCode::OK, "GET /status/shop");
    let check: Check = response.json().await.expect("one check, as JSON");
    assert_eq!(check, up("shop", "2.4.1"));
}

#[tokio::test]
async fn an_endpoint_that_is_not_up_answers_503_with_its_check() {
    let address = serve_app(router(board())).await;

    for (path, expected) in [
        ("/status/basket", down("basket", Problem::HttpStatus(503))),
        ("/status/search", down("search", Problem::TimedOut)),
        ("/status/mail", unchecked("mail")),
    ] {
        let response = get(address, path).await;
        assert_eq!(
            response.status(),
            StatusCode::SERVICE_UNAVAILABLE,
            "GET {path}"
        );
        let check: Check = response.json().await.expect("one check, as JSON");
        assert_eq!(check, expected, "GET {path}");
    }
}

#[tokio::test]
async fn a_name_the_page_does_not_know_is_404() {
    let address = serve_app(router(board())).await;

    let response = get(address, "/status/weather").await;

    assert_eq!(
        response.status(),
        StatusCode::NOT_FOUND,
        "GET /status/weather, for an endpoint that isn't on the board"
    );
}

#[tokio::test]
async fn the_page_shows_checks_recorded_after_it_started() {
    let board = board();
    let address = serve_app(router(board.clone())).await;

    board.record(up("mail", "1.9.0"));
    board.record(up("basket", "7.1.0"));

    let checks: Vec<Check> = get(address, "/status")
        .await
        .json()
        .await
        .expect("a JSON list of checks");
    assert_eq!(checks[0], up("basket", "7.1.0"), "GET /status");
    assert_eq!(checks[1], up("mail", "1.9.0"), "GET /status");

    let response = get(address, "/status/mail").await;
    assert_eq!(response.status(), StatusCode::OK, "GET /status/mail");
}

#[tokio::test]
async fn answers_are_json() {
    let address = serve_app(router(board())).await;

    for path in ["/status", "/status/shop", "/status/basket"] {
        let response = get(address, path).await;
        let content_type = response
            .headers()
            .get("content-type")
            .map(|value| value.to_str().unwrap_or_default().to_string());
        assert_eq!(
            content_type.as_deref(),
            Some("application/json"),
            "the Content-Type of GET {path}"
        );
    }
}
