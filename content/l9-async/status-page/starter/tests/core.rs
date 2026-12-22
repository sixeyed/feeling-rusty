mod common;

use common::{ms, nobody_listening, secs, within_five_seconds, Fakes};
use l9_status_page::{check, client, Check, Problem, Status};

fn down(name: &str, problem: Problem) -> Check {
    Check {
        name: name.to_string(),
        status: Status::Down { problem },
    }
}

#[tokio::test]
async fn a_healthy_endpoint_is_up_with_its_version() {
    let fakes = Fakes::start().await;
    let shop = fakes.endpoint("shop", "/up/2.4.1");

    let found = within_five_seconds(
        "check to answer for a healthy endpoint",
        check(&client(secs(2)), &shop),
    )
    .await;

    let expected = Check {
        name: "shop".to_string(),
        status: Status::Up {
            version: "2.4.1".to_string(),
        },
    };
    assert_eq!(found, expected);
}

#[tokio::test]
async fn an_error_status_is_down_even_when_the_body_looks_healthy() {
    let fakes = Fakes::start().await;
    let basket = fakes.endpoint("basket", "/answers/503");

    let found = within_five_seconds(
        "check to answer for an endpoint that answers 503",
        check(&client(secs(2)), &basket),
    )
    .await;

    assert_eq!(
        found,
        down("basket", Problem::HttpStatus(503)),
        "a 503 is down, whatever its body says: is the status code checked before the body is read?"
    );
}

#[tokio::test]
async fn a_page_that_is_not_there_is_down_with_404() {
    let fakes = Fakes::start().await;
    let search = fakes.endpoint("search", "/nothing-here");

    let found = within_five_seconds(
        "check to answer for an endpoint that answers 404",
        check(&client(secs(2)), &search),
    )
    .await;

    assert_eq!(found, down("search", Problem::HttpStatus(404)));
}

#[tokio::test]
async fn a_body_that_is_not_health_json_is_a_bad_body() {
    let fakes = Fakes::start().await;
    let client = client(secs(2));

    for (name, path) in [("web page", "/not-json"), ("other json", "/wrong-json")] {
        let endpoint = fakes.endpoint(name, path);
        let found = within_five_seconds(
            "check to answer for an endpoint with the wrong body",
            check(&client, &endpoint),
        )
        .await;
        assert_eq!(found, down(name, Problem::BadBody), "the body from {path}");
    }
}

#[tokio::test]
async fn an_endpoint_that_never_answers_times_out() {
    let fakes = Fakes::start().await;
    let reports = fakes.endpoint("reports", "/silent");

    let found = within_five_seconds(
        "check to give up on an endpoint that never answers, with a client timeout of 100ms",
        check(&client(ms(100)), &reports),
    )
    .await;

    assert_eq!(found, down("reports", Problem::TimedOut));
}

#[tokio::test]
async fn the_client_gives_up_on_a_request_after_its_timeout() {
    let fakes = Fakes::start().await;
    let url = fakes.endpoint("reports", "/silent").url;

    let answer = within_five_seconds(
        "a request from client(100ms) to give up on an endpoint that never answers",
        client(ms(100)).get(url).send(),
    )
    .await;

    let error = answer.expect_err("an endpoint that never answers can't have answered");
    assert!(error.is_timeout(), "expected a timeout, not: {error}");
}

#[tokio::test]
async fn an_address_with_nothing_listening_is_unreachable() {
    let mail = nobody_listening("mail");

    let found = within_five_seconds(
        "check to answer for an address where nothing is listening",
        check(&client(secs(2)), &mail),
    )
    .await;

    assert_eq!(found, down("mail", Problem::Unreachable));
}
