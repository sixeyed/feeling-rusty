//! Labels and notices. Titles here are plain ASCII.

/// A reminder like `Dune is due back in 3 days`.
pub fn due_notice(title: &str, days: u32) -> String {
    format!("{title} is due back in {days} days")
}

/// The longest title on the shelf (the first one, if several are equally
/// long), or `""` if the shelf is empty.
pub fn longest_title(shelf: &[String]) -> &str {
    let mut longest = "";
    for title in shelf {
        if title.len() > longest.len() {
            longest = title;
        }
    }
    longest
}

/// What fits on the spine: the title without surrounding spaces, cut down to
/// its first 12 characters if it is longer than that.
pub fn spine_label(title: &str) -> &str {
    let trimmed = title.trim();
    if trimmed.len() > 12 {
        &trimmed[..12]
    } else {
        trimmed
    }
}
