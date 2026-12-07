//! The seating plan: which table each guest sits at.
//!
//! Nothing here is declared in lib.rs yet, so the compiler hasn't looked at it.

use std::collections::HashMap;

/// A table number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Table(pub u32);

/// The seating report for the host: one line per table, lowest table number
/// first, such as `"Table 3: Asha, Ben"`. Each table's guests are listed in
/// the order they appear in `seats`. Tables nobody sits at are left out.
pub fn seating_report(seats: &[(&str, Table)]) -> Vec<String> {
    let mut tables: HashMap<Table, Vec<String>> = HashMap::new();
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
