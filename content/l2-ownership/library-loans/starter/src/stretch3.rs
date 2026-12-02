//! Late fees. Loans here are `(title, days_out)` pairs.
//!
//! Nothing here is declared in lib.rs yet, so the compiler hasn't looked at it.

const FREE_DAYS: u32 = 14;
const PENCE_PER_DAY: u32 = 20;
const MAX_FINE: u32 = 500;

/// The fine, in pence, for a loan that has been out for `days_out` days:
/// nothing for the first 14 days, then 20p a day, never more than 500p.
pub fn fine_for(days_out: u32) -> u32 {
    let days = days_out.clone();
    if days <= FREE_DAYS {
        return 0;
    }
    let fine = (days.clone() - FREE_DAYS) * PENCE_PER_DAY;
    fine.min(MAX_FINE)
}

/// How the catalogue prints a title: trimmed and in capitals.
pub fn catalogue_name(title: String) -> String {
    title.trim().to_uppercase()
}

/// A notice like `DUNE: 20 days out, fine 120p. Please return Dune.`
pub fn fine_notice(title: String, days_out: u32) -> String {
    let fine = fine_for(days_out);
    let name = catalogue_name(title);
    format!("{name}: {days_out} days out, fine {fine}p. Please return {title}.")
}

/// The fines for every loan, added up.
pub fn total_fines(loans: &[(String, u32)]) -> u32 {
    let mut total = 0;
    for loan in loans {
        let (_title, days) = *loan;
        total += fine_for(days.clone());
    }
    total
}

/// The title that has been out the longest (the first one, if there's a tie),
/// or `""` if there are no loans.
pub fn most_overdue(loans: &[(String, u32)]) -> &str {
    let mut title = String::new();
    let mut most_days = 0;
    for loan in loans {
        if loan.1 > most_days {
            most_days = loan.1;
            title = loan.0;
        }
    }
    &title
}
