//! Where a long word can be broken across two lines.
//!
//! Copyright 2025 Petra Lindqvist. This program is free software: you can
//! redistribute it and/or modify it under the terms of the GNU General
//! Public License as published by the Free Software Foundation, version 3.

/// The character positions in `word` after which it may be broken: after a
/// hyphen or a soft hyphen (U+00AD).
pub fn break_points(word: &str) -> Vec<usize> {
    word.chars()
        .enumerate()
        .filter(|&(_, c)| c == '-' || c == '\u{ad}')
        .map(|(at, _)| at + 1)
        .collect()
}

/// The last place in `word` it may be broken that leaves at most `chars`
/// characters before the break.
pub fn last_break_within(word: &str, chars: usize) -> Option<usize> {
    break_points(word)
        .into_iter()
        .filter(|&at| at <= chars)
        .last()
}
