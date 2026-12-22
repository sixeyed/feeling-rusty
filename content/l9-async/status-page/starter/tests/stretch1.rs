mod common;

use common::{eventually, ms, nobody_listening, secs, within_two_seconds, Fakes};
use l9_status_page::{client, Board, Check, Checker, Problem, Status};
use tokio::time::{sleep, Instant};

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

#[tokio::test]
async fn check_all_records_every_endpoint_on_the_board() {
    let fakes = Fakes::start().await;
    let endpoints = vec![
        fakes.endpoint("shop", "/up/2.4.1"),
        fakes.endpoint("basket", "/answers/503"),
        nobody_listening("mail"),
    ];
    let board = Board::new(&endpoints);
    let checker = Checker::new(client(secs(2)), endpoints);

    within_two_seconds("check_all to finish", checker.check_all(&board)).await;

    assert_eq!(
        board.all(),
        vec![
            down("basket", Problem::HttpStatus(503)),
            down("mail", Problem::Unreachable),
            up("shop", "2.4.1"),
        ]
    );
}

#[tokio::test]
async fn check_all_keeps_to_its_limit() {
    let fakes = Fakes::start().await;
    let endpoints: Vec<_> = (1..=6)
        .map(|n| fakes.endpoint(&format!("service {n}"), &format!("/held/{n}")))
        .collect();
    let board = Board::new(&endpoints);
    let checker = Checker::new(client(secs(5)), endpoints).max_concurrent(2);

    let round = tokio::spawn({
        let board = board.clone();
        async move { checker.check_all(&board).await }
    });
    eventually("two checks to be in flight, with a limit of 2", || {
        fakes.in_flight() >= 2
    })
    .await;
    // Long enough for any check beyond the limit to arrive too.
    sleep(ms(100)).await;
    assert_eq!(
        fakes.in_flight(),
        2,
        "with a limit of 2, this many checks were in flight at once"
    );

    fakes.open_gate();
    within_two_seconds("check_all to finish once the gate opened", round)
        .await
        .expect("check_all panicked");
    assert_eq!(
        fakes.most_in_flight(),
        2,
        "with a limit of 2, this many checks were in flight at once"
    );
    assert!(board.all().iter().all(|check| check.status.is_up()));
}

#[tokio::test]
async fn a_slow_check_holds_one_slot_not_the_round() {
    let fakes = Fakes::start().await;
    let endpoints = vec![
        fakes.endpoint("slow", "/held/slow"),
        fakes.endpoint("shop", "/up/1.0.0"),
        fakes.endpoint("search", "/up/2.0.0"),
    ];
    let board = Board::new(&endpoints);
    let checker = Checker::new(client(secs(5)), endpoints).max_concurrent(2);

    let round = tokio::spawn({
        let board = board.clone();
        async move { checker.check_all(&board).await }
    });
    eventually(
        "both quick endpoints to be checked while the slow one holds one of the 2 slots",
        || fakes.hits("/up/1.0.0") == 1 && fakes.hits("/up/2.0.0") == 1,
    )
    .await;

    fakes.open_gate();
    within_two_seconds("check_all to finish once the gate opened", round)
        .await
        .expect("check_all panicked");
}

#[tokio::test]
async fn check_all_records_each_result_as_it_comes_in() {
    let fakes = Fakes::start().await;
    let endpoints = vec![
        fakes.endpoint("quick", "/up/5.0.0"),
        fakes.endpoint("slow", "/held/slow"),
    ];
    let board = Board::new(&endpoints);
    let checker = Checker::new(client(secs(5)), endpoints);

    let round = tokio::spawn({
        let board = board.clone();
        async move { checker.check_all(&board).await }
    });
    eventually(
        "the quick endpoint's check to be on the board while the slow one is still in flight",
        || board.get("quick") == Some(up("quick", "5.0.0")),
    )
    .await;
    assert_eq!(board.get("slow").unwrap().status, Status::Unchecked);

    fakes.open_gate();
    within_two_seconds("check_all to finish once the gate opened", round)
        .await
        .expect("check_all panicked");
    assert_eq!(board.get("slow"), Some(up("slow", "1.0.0")));
}

#[tokio::test]
async fn the_checker_checks_as_soon_as_it_starts() {
    let fakes = Fakes::start().await;
    let endpoints = vec![fakes.endpoint("shop", "/up/2.4.1")];
    let board = Board::new(&endpoints);

    let checker = Checker::new(client(secs(2)), endpoints)
        .every(secs(3600))
        .spawn(board.clone());

    eventually(
        "the first check, from a checker that checks every hour",
        || board.get("shop") == Some(up("shop", "2.4.1")),
    )
    .await;
    checker.abort();
}

#[tokio::test]
async fn the_checker_checks_again_every_interval() {
    let fakes = Fakes::start().await;
    let endpoints = vec![fakes.endpoint("shop", "/up/2.4.1")];
    let board = Board::new(&endpoints);
    let started = Instant::now();

    let checker = Checker::new(client(secs(2)), endpoints)
        .every(ms(50))
        .spawn(board.clone());

    eventually(
        "three checks, from a checker that checks every 50ms",
        || fakes.hits("/up/2.4.1") >= 3,
    )
    .await;
    assert!(
        started.elapsed() >= ms(100),
        "three rounds of checks took {:?}, but with a round every 50ms the third can't start before 100ms",
        started.elapsed()
    );
    checker.abort();
}

#[tokio::test]
async fn the_board_keeps_each_endpoints_latest_check() {
    let fakes = Fakes::start().await;
    let endpoints = vec![fakes.endpoint("payments", "/flaky")];
    let board = Board::new(&endpoints);

    let checker = Checker::new(client(secs(2)), endpoints)
        .every(ms(20))
        .spawn(board.clone());

    eventually("payments to show as up", || {
        board.get("payments") == Some(up("payments", "3.0.0"))
    })
    .await;
    fakes.set_up(false);
    eventually("payments to show as down, once it answered 503", || {
        board.get("payments") == Some(down("payments", Problem::HttpStatus(503)))
    })
    .await;
    checker.abort();
}
