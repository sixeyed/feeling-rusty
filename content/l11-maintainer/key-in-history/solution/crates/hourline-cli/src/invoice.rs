//! `hourline invoice`: one client's hours as an import file for Tallowbook,
//! the invoicing service (#97).
//!
//! Tallowbook reads the file on its Imports page and makes a draft invoice
//! from it, one line per project, in the account the file's key belongs to.

use std::fmt;

use hourline_report::Report;

/// The first line of every import file: its format, and the version of it.
const HEADER: &str = "tallowbook-import 1";

/// A key for a Tallowbook account. Every import file carries one.
///
/// Its `Debug` output hides the key, so that a `{:?}` in a log line or an
/// error message can't leak it:
///
/// ```
/// use hourline_cli::invoice::ApiKey;
///
/// let key = ApiKey::new("not-a-real-key");
/// assert_eq!(format!("{key:?}"), "ApiKey(<redacted>)");
/// assert_eq!(key.as_str(), "not-a-real-key");
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    /// The key, as Tallowbook gave it.
    pub fn new(key: impl Into<String>) -> ApiKey {
        ApiKey(key.into())
    }

    /// The key in [`KEY_VARIABLE`], looked up with `env` when hourline runs,
    /// or `None` if it isn't set or is empty. Reading it at run time keeps it
    /// out of the source and out of the binary, which anyone can read.
    pub fn from_env(env: &dyn Fn(&str) -> Option<String>) -> Option<ApiKey> {
        env(KEY_VARIABLE)
            .filter(|key| !key.trim().is_empty())
            .map(ApiKey::new)
    }

    /// The key's text, as the import file needs it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKey(<redacted>)")
    }
}

/// The environment variable that holds the key.
pub const KEY_VARIABLE: &str = "TALLOWBOOK_KEY";

/// The import file for `client`'s time in `report`, which is grouped by
/// project: the key, the client, the dates, a line for each project with its
/// time in decimal hours, and the total.
pub fn import_file(report: &Report, client: &str, key: &ApiKey) -> String {
    let mut lines = vec![
        HEADER.to_string(),
        format!("key {}", key.as_str()),
        format!("client {client}"),
    ];
    if let Some(range) = report.range {
        lines.push(format!("from {}", range.start()));
        lines.push(format!("to {}", range.end()));
    }
    for group in &report.groups {
        lines.push(format!("line {} {}", group.key, group.total.decimal()));
    }
    lines.push(format!("total {}", report.total.decimal()));
    lines.iter().map(|line| format!("{line}\n")).collect()
}
