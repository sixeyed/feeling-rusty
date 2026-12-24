//! Colour text for a terminal.
//!
//! ```
//! use termhue::{paint, Hue};
//!
//! assert_eq!(paint("ok", Hue::Plain), "ok");
//! ```

/// A colour, or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hue {
    Plain,
    Red,
    Green,
    Dim,
}

/// `text` in `hue`, as ANSI escape codes.
pub fn paint(text: &str, hue: Hue) -> String {
    let code = match hue {
        Hue::Plain => return text.to_string(),
        Hue::Red => "31",
        Hue::Green => "32",
        Hue::Dim => "2",
    };
    format!("\u{1b}[{code}m{text}\u{1b}[0m")
}

/// The colours the terminal can show, as `hueprobe` found them.
pub fn profile() -> &'static str {
    hueprobe::profile()
}
