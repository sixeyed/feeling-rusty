//! The returns desk. Loans are `(title, member)` pairs.
//!
//! Nothing here is declared in lib.rs yet, so the compiler hasn't looked at it.

/// Puts `title` at the end of the shelf and returns a notice naming the title
/// that is first on the shelf, and how many others were already there with it:
/// `Dune joins Emma and 2 others`.
///
/// The shelf must not be empty.
pub fn welcome(shelf: &mut Vec<String>, title: &str) -> String {
    let first = &shelf[0];
    let others = shelf.len() - 1;
    shelf.push(title.to_string());
    format!("{title} joins {first} and {others} others")
}

/// Hands a loan over to another member and returns a note like
/// `loan 2 of 3: Emma is now with Ben`. `index` counts from zero.
pub fn transfer(loans: &mut [(String, String)], index: usize, new_member: &str) -> String {
    let loan = &mut loans[index];
    let total = loans.len();
    loan.1 = new_member.to_string();
    format!(
        "loan {} of {total}: {} is now with {}",
        index + 1,
        loan.0,
        loan.1
    )
}

/// `member` brings everything back: each of their loans is removed from
/// `loans` and its title goes on the end of the shelf, in loan order.
/// Returns how many titles came back.
pub fn return_all(
    shelf: &mut Vec<String>,
    loans: &mut Vec<(String, String)>,
    member: &str,
) -> usize {
    let mut returned = 0;
    let mut i = 0;
    for loan in loans.iter() {
        if loan.1 == member {
            shelf.push(loan.0);
            loans.remove(i);
            returned += 1;
        }
        i += 1;
    }
    returned
}
