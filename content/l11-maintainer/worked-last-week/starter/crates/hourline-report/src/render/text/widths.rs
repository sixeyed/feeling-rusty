//! Column widths for the text table.

/// The width a column needs: its widest cell, or its heading if that is
/// wider.
pub(super) fn column_width(cells: impl Iterator<Item = usize>, heading: usize) -> usize {
    cells.max().unwrap_or_default().max(heading)
}
