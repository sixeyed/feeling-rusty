//! Comma-separated values, for spreadsheets. Built with the `csv` feature.

use crate::report::{Group, Report};

/// Writes `report` as CSV: a header, then one row per group, or per
/// subgroup when there is a second level of grouping. Keys are written for
/// machines (`2026-11-02`, `acme/website`), and times in minutes and in
/// decimal hours:
///
/// ```text
/// month,client,minutes,hours
/// 2026-11,acme,1515,25.25
/// 2026-11,bramble,1005,16.75
/// ```
///
/// There is no total row, so that a spreadsheet can add the column up
/// without counting anything twice.
pub(crate) fn render(report: &Report) -> String {
    let mut header = vec![report.grouping.name()];
    if let Some(inner) = report.then_by {
        header.push(inner.name());
    }
    header.extend(["minutes", "hours"]);

    let mut out = row(header.into_iter().map(str::to_string));
    for group in &report.groups {
        if report.then_by.is_some() {
            for subgroup in &group.subgroups {
                out.push_str(&row(cells(&[group, subgroup])));
            }
        } else {
            out.push_str(&row(cells(&[group])));
        }
    }
    out
}

/// The cells of one row: the key of each level, then the innermost group's
/// time.
fn cells(levels: &[&Group]) -> impl Iterator<Item = String> {
    let innermost = levels[levels.len() - 1];
    let mut cells: Vec<String> = levels.iter().map(|group| group.key.code()).collect();
    cells.push(innermost.total.minutes().to_string());
    cells.push(innermost.total.decimal().to_string());
    cells.into_iter()
}

/// One line of CSV, with any cell that needs it quoted.
fn row(cells: impl Iterator<Item = String>) -> String {
    let quoted: Vec<String> = cells.map(|cell| quoted(&cell)).collect();
    format!("{}\n", quoted.join(","))
}

/// `cell` in quotes, with its own quotes doubled, if it has a comma, a quote
/// or a line break in it; otherwise `cell` as it is.
fn quoted(cell: &str) -> String {
    if cell.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::quoted;
    use crate::{Format, Grouping, Report, ReportOptions};
    use hourline_core::Timesheet;

    #[test]
    fn writes_one_row_per_innermost_group() {
        let sheet =
            Timesheet::parse("2026-11-02\n1h20m acme/website #review\n2026-11-03\n40m internal\n")
                .unwrap();
        let options = ReportOptions {
            grouping: Grouping::Month,
            then_by: Some(Grouping::Tag),
            ..ReportOptions::default()
        };
        assert_eq!(
            Format::Csv.render(&Report::build(&sheet, &options)),
            "month,tag,minutes,hours\n2026-11,review,80,1.33\n2026-11,,40,0.67\n"
        );
    }

    #[test]
    fn quotes_only_the_cells_that_need_it() {
        assert_eq!(quoted("acme/website"), "acme/website");
        assert_eq!(quoted("a,b"), "\"a,b\"");
        assert_eq!(quoted("say \"hi\""), "\"say \"\"hi\"\"\"");
    }

    #[test]
    fn writes_only_the_header_for_an_empty_report() {
        let sheet = Timesheet::parse("2026-11-02\n").unwrap();
        assert_eq!(
            Format::Csv.render(&Report::build(&sheet, &ReportOptions::default())),
            "project,minutes,hours\n"
        );
    }
}
