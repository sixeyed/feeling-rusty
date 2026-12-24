//! Box-drawing characters for lines and frames in a terminal.
//!
//! ```
//! assert_eq!(boxrule::LIGHT.rule(3), "───");
//! ```

/// A set of box-drawing characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    pub horizontal: char,
    pub vertical: char,
    pub top_left: char,
    pub top_right: char,
    pub bottom_left: char,
    pub bottom_right: char,
}

/// Thin lines.
pub const LIGHT: Style = Style {
    horizontal: '─',
    vertical: '│',
    top_left: '┌',
    top_right: '┐',
    bottom_left: '└',
    bottom_right: '┘',
};

/// Plain ASCII, for terminals without box drawing.
pub const ASCII: Style = Style {
    horizontal: '-',
    vertical: '|',
    top_left: '+',
    top_right: '+',
    bottom_left: '+',
    bottom_right: '+',
};

impl Style {
    /// A horizontal line `columns` wide.
    pub fn rule(&self, columns: usize) -> String {
        std::iter::repeat(self.horizontal).take(columns).collect()
    }

    /// `lines` in a frame, each padded to the widest of them.
    pub fn frame(&self, lines: &[&str]) -> Vec<String> {
        let inner = lines
            .iter()
            .map(|line| glyhpspan::width(line))
            .max()
            .unwrap_or(0);
        let mut framed = vec![format!(
            "{}{}{}",
            self.top_left,
            self.rule(inner),
            self.top_right
        )];
        for line in lines {
            let fill = " ".repeat(inner - glyhpspan::width(line));
            framed.push(format!("{}{line}{fill}{}", self.vertical, self.vertical));
        }
        framed.push(format!(
            "{}{}{}",
            self.bottom_left,
            self.rule(inner),
            self.bottom_right
        ));
        framed
    }
}
