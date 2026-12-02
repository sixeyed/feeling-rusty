//! Library loans: the lending desk of a very small library.
//!
//! The shelf is a `Vec<String>` of titles. Loans are `(title, member)` pairs.

pub mod stretch1;
pub mod stretch2;
pub mod stretch3;

/// How many titles are on the shelf.
pub fn count_titles(shelf: &[String]) -> usize {
    shelf.len()
}

/// True if `title` is on the shelf.
pub fn is_available(shelf: &[String], title: &str) -> bool {
    for t in shelf {
        if t == title {
            return true;
        }
    }
    false
}

/// Puts a new title at the end of the shelf.
pub fn add_title(shelf: &mut Vec<String>, title: &str) {
    shelf.push(title.to_string());
}

/// Lends `title` to `member`: the title leaves the shelf and a
/// `(title, member)` loan is recorded at the end of `loans`.
/// Returns false, and changes nothing, if the title isn't on the shelf.
pub fn lend(
    shelf: &mut Vec<String>,
    loans: &mut Vec<(String, String)>,
    title: &str,
    member: &str,
) -> bool {
    if !is_available(shelf, title) {
        return false;
    }
    let mut position = 0;
    while shelf[position] != title {
        position += 1;
    }
    let book = shelf.remove(position);
    loans.push((book, member.to_string()));
    true
}

/// A one-line status, like `On the shelf (2): Dune, Emma. Out on loan: 1.`
pub fn summary(shelf: &[String], loans: &[(String, String)]) -> String {
    let count = count_titles(shelf);
    let titles = shelf.join(", ");
    let on_loan = loans.len();
    format!("On the shelf ({count}): {titles}. Out on loan: {on_loan}.")
}
