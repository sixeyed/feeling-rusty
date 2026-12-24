//! Wrap text to a width measured in terminal columns.
//!
//! ```
//! assert_eq!(wrapline::wrap("a cup of tea", 6), ["a cup", "of tea"]);
//! ```

/// `text` broken into lines of at most `columns` columns, at spaces where
/// it can be, and inside a long word where it can't.
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let columns = columns.max(1);
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let needed =
            glyphspan::width(&line) + usize::from(!line.is_empty()) + glyphspan::width(word);
        if needed <= columns {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
            continue;
        }
        if !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        let mut rest = word;
        while glyphspan::width(rest) > columns {
            let at = softhyphen::last_break_within(rest, columns).unwrap_or(columns);
            let (head, tail) =
                rest.split_at(rest.char_indices().nth(at).map_or(rest.len(), |(i, _)| i));
            lines.push(head.to_string());
            rest = tail;
        }
        line.push_str(rest);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}
