//! The seating plan: which table each guest sits at.

use std::collections::BTreeMap;

/// A table number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Table(pub u32);

/// The seating report for the host: one line per table, lowest table number
/// first, such as `"Table 3: Asha, Ben"`. Each table's guests are listed in
/// the order they appear in `seats`. Tables nobody sits at are left out.
pub fn seating_report(seats: &[(&str, Table)]) -> Vec<String> {
    let mut tables: BTreeMap<Table, Vec<String>> = BTreeMap::new();
    for (name, table) in seats {
        match tables.get_mut(table) {
            Some(names) => names.push(name.to_string()),
            None => {
                tables.insert(*table, vec![name.to_string()]);
            }
        }
    }
    let mut lines = Vec::new();
    for (table, names) in &tables {
        lines.push(format!("Table {}: {}", table.0, names.join(", ")));
    }
    lines
}
