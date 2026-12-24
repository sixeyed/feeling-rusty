//! `hourline invoice`: one client's hours as an import file for Tallowbook,
//! the invoicing service (#97).
//!
//! Tallowbook reads the file on its Imports page and makes a draft invoice
//! from it, one line per project, in the account the file's key belongs to.

use std::fmt::Write;

use hourline_report::Report;

/// The first line of every import file: its format, and the version of it.
const HEADER: &str = "tallowbook-import 1";

/// A key for a Tallowbook account. Every import file carries one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    /// The key, as Tallowbook gave it.
    pub fn new(key: impl Into<String>) -> ApiKey {
        ApiKey(key.into())
    }

    /// The key's text, as the import file needs it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The key this copy of hourline was built with: `TALLOWBOOK_KEY`, as it was
/// set when hourline was compiled, so that the key isn't in the source.
pub fn built_in_key() -> Option<ApiKey> {
    option_env!("TALLOWBOOK_KEY").map(ApiKey::new)
}

/// The import file for `client`'s time in `report`, which is grouped by
/// project: the key, the client, the dates, a line for each project with its
/// time in decimal hours, and the total.
pub fn import_file(report: &Report, client: &str, key: &ApiKey) -> String {
    let mut file = String::new();
    writeln!(file, "{HEADER}").unwrap();
    writeln!(file, "key {}", key.as_str()).unwrap();
    writeln!(file, "client {client}").unwrap();
    if let Some(range) = report.range {
        writeln!(file, "from {}", range.start()).unwrap();
        writeln!(file, "to {}", range.end()).unwrap();
    }
    for group in &report.groups {
        writeln!(file, "line {} {}", group.key, group.total.decimal()).unwrap();
    }
    writeln!(file, "total {}", report.total.decimal()).unwrap();
    file
}
