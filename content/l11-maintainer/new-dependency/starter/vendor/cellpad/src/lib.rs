//! Pad a cell of a table to a width in terminal columns.
//!
//! ```
//! use cellpad::{pad, Align};
//!
//! assert_eq!(pad("7", 3, Align::Right), "  7");
//! ```

/// Which side of its cell text sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
}

/// `text` padded with spaces to `columns` columns, or as it is if it's
/// already that wide.
pub fn pad(text: &str, columns: usize, align: Align) -> String {
    let fill = fillchar::fill(
        fillchar::SPACE,
        columns.saturating_sub(glyphspan::width(text)),
    );
    match align {
        Align::Left => format!("{text}{fill}"),
        Align::Right => format!("{fill}{text}"),
    }
}
