//! Which entries go on an invoice.

use hourline_core::{Entry, Select};

/// The entries that aren't tagged `#unbilled`.
///
/// hourline's `Filter` can keep the entries with a tag, but not leave them
/// out (hourline issue #160), so billsmith has a rule of its own.
#[derive(Debug, Clone, Copy, Default)]
pub struct Billable;

impl Select for Billable {
    fn selects(&self, entry: &Entry) -> bool {
        !entry.has_tag("unbilled")
    }
}
