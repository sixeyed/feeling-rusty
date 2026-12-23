//! The endpoints the status page watches, and what a check of one finds.

use serde::{Deserialize, Serialize};

/// A service to watch: its name on the page, and the URL of its health
/// endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub name: String,
    pub url: String,
}

impl Endpoint {
    /// The endpoint called `name`, at `url`.
    pub fn new(name: &str, url: &str) -> Endpoint {
        Endpoint {
            name: name.to_string(),
            url: url.to_string(),
        }
    }

    /// Reads `name=url`, as `main` takes endpoints on the command line.
    pub fn parse(text: &str) -> Option<Endpoint> {
        let (name, url) = text.split_once('=')?;
        Some(Endpoint::new(name, url))
    }
}

/// What a healthy endpoint answers with, as JSON: `{"version": "2.4.1"}`.
/// Any other fields in the body are ignored.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Health {
    pub version: String,
}

/// The latest news of one endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    /// The endpoint's name.
    pub name: String,
    pub status: Status,
}

/// How an endpoint is doing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Status {
    /// Not checked yet.
    Unchecked,
    /// It answered `200 OK` with its health.
    Up { version: String },
    /// It didn't.
    Down { problem: Problem },
}

impl Status {
    /// Whether the endpoint is up.
    pub fn is_up(&self) -> bool {
        matches!(self, Status::Up { .. })
    }
}

/// Why an endpoint is down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    /// Nothing answered at that address.
    Unreachable,
    /// It didn't answer in time.
    TimedOut,
    /// It answered with an error status, such as 503.
    HttpStatus(u16),
    /// It answered `200 OK`, but the body wasn't its health.
    BadBody,
}
