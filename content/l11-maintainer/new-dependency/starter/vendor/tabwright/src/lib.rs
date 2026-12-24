//! Text tables for the terminal, lined up by display width.
//!
//! ```
//! use tabwright::{Align, Table};
//!
//! let mut table = Table::new(&[Align::Left, Align::Right]);
//! table.row(["tea", "2"]);
//! table.row(["coffee", "11"]);
//! table.rule();
//! table.row(["total", "13"]);
//! assert_eq!(table.render(), "tea      2\ncoffee  11\n──────────\ntotal   13\n");
//! ```

pub use termhue::Hue;

/// Where text sits in its column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
    /// Numbers lined up on their decimal points.
    Decimal,
}

#[derive(Debug, Clone)]
enum Line {
    Cells(Vec<String>),
    Rule,
    Blank,
}

/// A table, built a row at a time and rendered as text.
#[derive(Debug, Clone)]
pub struct Table {
    aligns: Vec<Align>,
    gap: usize,
    lines: Vec<Line>,
}

impl Table {
    /// A table with a column for each of `aligns`, two spaces apart.
    pub fn new(aligns: &[Align]) -> Table {
        Table {
            aligns: aligns.to_vec(),
            gap: 2,
            lines: Vec::new(),
        }
    }

    /// Sets the spaces between columns.
    pub fn gap(mut self, columns: usize) -> Table {
        self.gap = columns;
        self
    }

    /// Adds a row. Missing cells are empty; extra ones are left out.
    pub fn row<I, S>(&mut self, cells: I)
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut cells: Vec<String> = cells.into_iter().map(Into::into).collect();
        cells.resize(self.aligns.len(), String::new());
        self.lines.push(Line::Cells(cells));
    }

    /// Adds a line across the whole table.
    pub fn rule(&mut self) {
        self.lines.push(Line::Rule);
    }

    /// Adds an empty line.
    pub fn blank(&mut self) {
        self.lines.push(Line::Blank);
    }

    /// The cells of each row, with decimal columns lined up.
    fn cells(&self) -> Vec<Vec<String>> {
        let mut rows: Vec<Vec<String>> = self
            .lines
            .iter()
            .filter_map(|line| match line {
                Line::Cells(cells) => Some(cells.clone()),
                _ => None,
            })
            .collect();
        for (column, align) in self.aligns.iter().enumerate() {
            if *align == Align::Decimal {
                let numbers: Vec<&str> = rows.iter().map(|row| row[column].as_str()).collect();
                let aligned = numalign::align(&numbers);
                for (row, number) in rows.iter_mut().zip(aligned) {
                    row[column] = number;
                }
            }
        }
        rows
    }

    /// How wide each column is: its widest cell.
    fn widths(&self, rows: &[Vec<String>]) -> Vec<usize> {
        (0..self.aligns.len())
            .map(|column| {
                rows.iter()
                    .map(|row| glyphspan::width(&row[column]))
                    .max()
                    .unwrap_or(0)
            })
            .collect()
    }

    /// The table's width in columns of the terminal.
    pub fn width(&self) -> usize {
        let widths = self.widths(&self.cells());
        widths.iter().sum::<usize>() + self.gap * widths.len().saturating_sub(1)
    }

    /// The table as lines of text, each ending in a newline, with no spaces
    /// at the ends of lines.
    pub fn render(&self) -> String {
        let rows = self.cells();
        let widths = self.widths(&rows);
        let total = widths.iter().sum::<usize>() + self.gap * widths.len().saturating_sub(1);
        let gap = " ".repeat(self.gap);
        let mut rows = rows.into_iter();
        let mut out = String::new();
        for line in &self.lines {
            match line {
                Line::Cells(_) => {
                    let row = rows.next().unwrap_or_default();
                    let cells: Vec<String> = row
                        .iter()
                        .zip(&widths)
                        .zip(&self.aligns)
                        .map(|((cell, width), align)| {
                            let side = match align {
                                Align::Left | Align::Decimal => cellpad::Align::Left,
                                Align::Right => cellpad::Align::Right,
                            };
                            cellpad::pad(cell, *width, side)
                        })
                        .collect();
                    out.push_str(cells.join(&gap).trim_end());
                }
                Line::Rule => out.push_str(&boxrule::LIGHT.rule(total)),
                Line::Blank => {}
            }
            out.push('\n');
        }
        out
    }

    /// The table in a frame of box-drawing characters.
    pub fn framed(&self) -> String {
        let text = self.render();
        let lines: Vec<&str> = text.lines().collect();
        let mut out = boxrule::LIGHT.frame(&lines).join("\n");
        out.push('\n');
        out
    }
}

/// `text` wrapped to `columns`, for a cell that would be too wide.
pub fn wrap_cell(text: &str, columns: usize) -> Vec<String> {
    wrapline::wrap(text, columns)
}

/// `text` in a colour, for a terminal that shows them.
pub fn paint(text: &str, hue: Hue) -> String {
    if termhue::profile() == "none" {
        text.to_string()
    } else {
        termhue::paint(text, hue)
    }
}
