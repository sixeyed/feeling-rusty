//! Library loans: the lending desk of a very small library.
//!
//! The shelf is a `Vec<String>` of titles. Loans are `(title, member)` pairs.
//!
//! This file does not compile yet. Every function does the right thing in
//! spirit, but gets ownership wrong. Fix the mistakes so each function has
//! the signature given in the brief.

/// How many titles are on the shelf.
pub fn count_titles(shelf: Vec<String>) -> usize {
    shelf.len()
}

/// True if `title` is on the shelf.
pub fn is_available(shelf: Vec<String>, title: String) -> bool {
    for t in shelf {
        if t == title {
            return true;
        }
    }
    false
}

/// Puts a new title at the end of the shelf.
pub fn add_title(shelf: &Vec<String>, title: &str) {
    shelf.push(title);
}

/// Lends `title` to `member`: the title leaves the shelf and a
/// `(title, member)` loan is recorded at the end of `loans`.
/// Returns false, and changes nothing, if the title isn't on the shelf.
pub fn lend(
    shelf: Vec<String>,
    loans: Vec<(String, String)>,
    title: String,
    member: String,
) -> bool {
    if !is_available(shelf, title) {
        return false;
    }
    let mut position = 0;
    while shelf[position] != title {
        position += 1;
    }
    let book = shelf.remove(position);
    loans.push((book, member));
    true
}

/// A one-line status, like `On the shelf (2): Dune, Emma. Out on loan: 1.`
pub fn summary(shelf: Vec<String>, loans: Vec<(String, String)>) -> String {
    let count = count_titles(shelf);
    let titles = shelf.join(", ");
    let on_loan = loans.len();
    format!("On the shelf ({count}): {titles}. Out on loan: {on_loan}.")
}
