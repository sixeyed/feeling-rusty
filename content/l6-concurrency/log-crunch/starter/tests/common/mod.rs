#![allow(dead_code)]

/// Turns string literals into the owned lines the API takes.
pub fn lines(raw: &[&str]) -> Vec<String> {
    raw.iter().map(|line| line.to_string()).collect()
}

/// Three chunks of a small access log, including two lines that don't parse.
pub fn sample_chunks() -> Vec<Vec<String>> {
    vec![
        lines(&[
            "GET /orders 200 35",
            "POST /orders 201 120",
            "GET /health 200 1",
            "GET /orders 500 900",
        ]),
        lines(&[
            "GET /users 200 20",
            "this line is rubbish",
            "GET /users 404 4",
            "PUT /users 503 2000",
            "GET /health 200 1",
        ]),
        lines(&[
            "DELETE /orders 204 60",
            "GET /orders 502 1500",
            "GET /orders two-hundred 10",
        ]),
    ]
}
