//! Line up a column of numbers on their decimal points.
//!
//! ```
//! assert_eq!(numalign::align(&["1.5", "12.25", "3"]), [" 1.5 ", "12.25", " 3   "]);
//! ```

/// Each of `numbers` padded with spaces so that their decimal points (or
/// where a point would be) line up.
pub fn align(numbers: &[&str]) -> Vec<String> {
    let split: Vec<(&str, &str)> = numbers
        .iter()
        .map(|number| match number.find('.') {
            Some(at) => number.split_at(at),
            None => (*number, ""),
        })
        .collect();
    let whole = split.iter().map(|(w, _)| w.len()).max().unwrap_or(0);
    let fraction = split.iter().map(|(_, f)| f.len()).max().unwrap_or(0);
    split
        .iter()
        .map(|(w, f)| {
            let mut bytes = vec![b' '; whole - w.len()];
            bytes.extend_from_slice(w.as_bytes());
            bytes.extend_from_slice(f.as_bytes());
            bytes.resize(whole + fraction, b' ');
            // SAFETY: every byte is a space or comes from a `&str`, and the
            // `&str`s were split at a '.', which is a character boundary, so
            // the bytes are valid UTF-8.
            unsafe { String::from_utf8_unchecked(bytes) }
        })
        .collect()
}
