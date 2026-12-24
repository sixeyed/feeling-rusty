//! A Markdown table, for issues, wikis and email.

use std::fmt::Write;

use crate::report::Report;

/// Writes `report` as a Markdown table, with a column for each level of
/// grouping, the time, and the time in decimal hours:
///
/// ```text
/// | Month | Client | Time | Hours |
/// | --- | --- | ---: | ---: |
/// | November 2026 | | 46h 45m | 46.75 |
/// | | acme | 25h 15m | 25.25 |
/// | | bramble | 16h 45m | 16.75 |
/// | | internal | 4h 45m | 4.75 |
/// | **Total** | | **46h 45m** | **46.75** |
/// ```
pub(crate) fn render(report: &Report) -> String {
    let mut headings = vec![capitalised(report.grouping.name())];
    if let Some(inner) = report.then_by {
        headings.push(capitalised(inner.name()));
    }
    let blanks = headings.len() - 1;

    let mut out = row(headings.iter().map(String::as_str).chain(["Time", "Hours"]));
    out += &row(headings.iter().map(|_| "---").chain(["---:", "---:"]));
    for group in &report.groups {
        let label = escaped(&group.key.to_string());
        let (time, hours) = (group.total.to_string(), group.total.decimal().to_string());
        out += &row(padded(&label, 0, blanks).chain([time.as_str(), hours.as_str()]));
        for subgroup in &group.subgroups {
            let label = escaped(&subgroup.key.to_string());
            let (time, hours) = (
                subgroup.total.to_string(),
                subgroup.total.decimal().to_string(),
            );
            out += &row(padded(&label, 1, 0).chain([time.as_str(), hours.as_str()]));
        }
    }
    let time = format!("**{}**", report.total);
    let hours = format!("**{}**", report.total.decimal());
    out += &row(padded("**Total**", 0, blanks).chain([time.as_str(), hours.as_str()]));
    out
}

/// One table row. An empty cell is written as a single space between its
/// pipes.
fn row<'a>(cells: impl Iterator<Item = &'a str>) -> String {
    let mut line = String::from("|");
    for cell in cells {
        if cell.is_empty() {
            line.push_str(" |");
        } else {
            let _ = write!(line, " {cell} |");
        }
    }
    line.push('\n');
    line
}

/// The grouping cells of a row: `before` empty cells, `label`, then `after`
/// empty cells.
fn padded(label: &str, before: usize, after: usize) -> impl Iterator<Item = &str> {
    let blank = |count| std::iter::repeat("").take(count);
    blank(before).chain([label]).chain(blank(after))
}

/// `name` with its first letter in upper case, for a column heading.
fn capitalised(name: &str) -> String {
    let mut letters = name.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// `text` with its pipes escaped, so they don't end the table cell.
fn escaped(text: &str) -> String {
    text.replace('|', "\\|")
}

#[cfg(test)]
mod tests {
    use crate::{Format, Grouping, Report, ReportOptions};
    use hourline_core::Timesheet;

    #[test]
    fn writes_a_table_with_a_column_per_grouping() {
        let sheet =
            Timesheet::parse("2026-11-02\n1h20m acme/website\n2026-11-03\n40m internal\n").unwrap();
        let options = ReportOptions {
            grouping: Grouping::Day,
            then_by: Some(Grouping::Project),
            ..ReportOptions::default()
        };
        assert_eq!(
            Format::Markdown.render(&Report::build(&sheet, &options)),
            "| Day | Project | Time | Hours |\n\
             | --- | --- | ---: | ---: |\n\
             | Mon 2 Nov 2026 | | 1h 20m | 1.33 |\n\
             | | acme/website | 1h 20m | 1.33 |\n\
             | Tue 3 Nov 2026 | | 40m | 0.67 |\n\
             | | internal | 40m | 0.67 |\n\
             | **Total** | | **2h 00m** | **2.00** |\n"
        );
    }

    #[test]
    fn writes_a_row_per_tag_and_counts_each_entry_once_in_the_total() {
        let sheet = Timesheet::parse("2026-11-02\n1h acme/website #review #design\n30m internal\n")
            .unwrap();
        let options = ReportOptions {
            grouping: Grouping::Tag,
            ..ReportOptions::default()
        };
        assert_eq!(
            Format::Markdown.render(&Report::build(&sheet, &options)),
            "| Tag | Time | Hours |\n\
             | --- | ---: | ---: |\n\
             | #design | 1h 00m | 1.00 |\n\
             | #review | 1h 00m | 1.00 |\n\
             | (untagged) | 30m | 0.50 |\n\
             | **Total** | **1h 30m** | **1.50** |\n"
        );
    }
}
