//! Search and highlight text without copying it.
//!
//! Everything here hands back slices of the text it was given wherever it
//! can, so searching a large document allocates almost nothing.

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

/// Every non-overlapping occurrence of `needle` in `text`, left to right.
/// An empty needle finds nothing.
///
/// The `'t` says the slices in the result borrow from `text`, and only from
/// `text`: the needle can be thrown away as soon as the call returns.
pub fn find_all<'t>(text: &'t str, needle: &str) -> Vec<&'t str> {
    if needle.is_empty() {
        return Vec::new();
    }
    text.matches(needle).collect()
}

/// The first line of `text` that contains `needle`, without its line ending.
pub fn first_line_with<'t>(text: &'t str, needle: &str) -> Option<&'t str> {
    text.lines().find(|line| line.contains(needle))
}

/// Which of `needles` occurs earliest in `text`: that needle, and its match
/// in `text`. A tie goes to the needle listed first, and an empty needle
/// never matches.
///
/// The needle comes back borrowed from wherever the caller keeps it, with
/// `'n`, and the match from `text`, with `'t`: either one can be kept after
/// the other has gone.
pub fn find_first<'t, 'n>(text: &'t str, needles: &[&'n str]) -> Option<(&'n str, &'t str)> {
    let (at, needle) = needles
        .iter()
        .filter(|needle| !needle.is_empty())
        .filter_map(|&needle| text.find(needle).map(|at| (at, needle)))
        .min_by_key(|&(at, _)| at)?;
    Some((needle, &text[at..at + needle.len()]))
}

/// If `part` is a slice of `text` (the very same bytes in memory, not just
/// equal characters), the byte offset where it starts. Otherwise `None`.
pub fn offset_of(text: &str, part: &str) -> Option<usize> {
    let text_start = text.as_ptr() as usize;
    let part_start = part.as_ptr() as usize;
    let inside = part_start >= text_start && part_start + part.len() <= text_start + text.len();
    inside.then(|| part_start - text_start)
}

/// Running totals that several highlighters can share.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Stats {
    /// How many times `highlight` has been called.
    pub searches: usize,
    /// How many matches those calls found in total.
    pub matches: usize,
    /// The needle of the most recent `highlight` call, if there has been one.
    pub last_needle: Option<String>,
}

/// Finds a needle in any text and marks it up. Borrows the needle and the
/// markers for `'a` rather than owning copies of them.
#[derive(Debug, Clone)]
pub struct Highlighter<'a> {
    needle: &'a str,
    open: &'a str,
    close: &'a str,
    stats: Option<Rc<RefCell<Stats>>>,
}

impl<'a> Highlighter<'a> {
    /// A highlighter that wraps matches in square brackets.
    pub fn new(needle: &'a str) -> Self {
        Self::with_markers(needle, "[", "]")
    }

    /// A highlighter that puts `open` before each match and `close` after it.
    pub fn with_markers(needle: &'a str, open: &'a str, close: &'a str) -> Self {
        Highlighter {
            needle,
            open,
            close,
            stats: None,
        }
    }

    /// Reports every later `highlight` call to `stats`, which may be shared
    /// with other highlighters.
    pub fn with_stats(mut self, stats: &Rc<RefCell<Stats>>) -> Self {
        self.stats = Some(Rc::clone(stats));
        self
    }

    /// The needle this highlighter looks for. It outlives the highlighter.
    pub fn needle(&self) -> &'a str {
        self.needle
    }

    /// Every match in `text`. The slices borrow from `text`, not from `self`.
    pub fn matches<'t>(&self, text: &'t str) -> Vec<&'t str> {
        find_all(text, self.needle)
    }

    /// `text` with every match wrapped in the markers. If there is nothing
    /// to mark, the original text is handed back without copying it.
    pub fn highlight<'t>(&self, text: &'t str) -> Cow<'t, str> {
        let count = self.matches(text).len();
        if let Some(stats) = &self.stats {
            let mut stats = stats.borrow_mut();
            stats.searches += 1;
            stats.matches += count;
            stats.last_needle = Some(self.needle.to_string());
        }
        if count == 0 {
            return Cow::Borrowed(text);
        }

        let extra = count * (self.open.len() + self.close.len());
        let mut marked = String::with_capacity(text.len() + extra);
        let mut rest = text;
        while let Some(at) = rest.find(self.needle) {
            let (before, from_match) = rest.split_at(at);
            let (found, after) = from_match.split_at(self.needle.len());
            marked.push_str(before);
            marked.push_str(self.open);
            marked.push_str(found);
            marked.push_str(self.close);
            rest = after;
        }
        marked.push_str(rest);
        Cow::Owned(marked)
    }
}
