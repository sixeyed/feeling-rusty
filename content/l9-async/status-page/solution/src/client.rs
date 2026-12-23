//! Checking one endpoint over HTTP.

use std::time::Duration;

use reqwest::Client;

use crate::{Check, Endpoint, Health, Problem, Status};

/// An HTTP client that gives up on any request that hasn't finished within
/// `timeout`, and asks every endpoint directly, never through a proxy.
pub fn client(timeout: Duration) -> Client {
    Client::builder()
        .timeout(timeout)
        .no_proxy()
        .build()
        .expect("a client with no TLS has nothing to fail on")
}

/// Asks `endpoint` how it is.
pub async fn check(client: &Client, endpoint: &Endpoint) -> Check {
    let status = match health(client, &endpoint.url).await {
        Ok(health) => Status::Up {
            version: health.version,
        },
        Err(problem) => Status::Down { problem },
    };
    Check {
        name: endpoint.name.clone(),
        status,
    }
}

async fn health(client: &Client, url: &str) -> Result<Health, Problem> {
    let response = client.get(url).send().await?.error_for_status()?;
    Ok(response.json::<Health>().await?)
}

impl From<reqwest::Error> for Problem {
    fn from(error: reqwest::Error) -> Problem {
        if let Some(status) = error.status() {
            Problem::HttpStatus(status.as_u16())
        } else if error.is_timeout() {
            Problem::TimedOut
        } else if error.is_decode() {
            Problem::BadBody
        } else {
            Problem::Unreachable
        }
    }
}
