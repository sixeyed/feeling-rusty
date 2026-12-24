//! The plain-text table, for the terminal.

use std::fmt::Write;

use crate::report::Report;

/// How far a subgroup is indented under its group.
const INDENT: usize = 2;

/// Writes `report` as an aligned table: the dates it covers, a line per
/// group with its subgroups indented beneath it, a rule, and the total.
///
/// ```text
/// Mon 2 Nov 2026 to Wed 11 Nov 2026
///
/// acme            25h 15m
///   acme/app      15h 45m
///   acme/website   9h 30m
/// bramble         16h 45m
///   bramble/api   16h 45m
/// internal         4h 45m
///   internal       4h 45m
/// ───────────────────────
/// Total           46h 45m
/// ```
pub(crate) fn render(report: &Report) -> String {
    let mut out = String::new();
    if let Some(range) = report.range {
        // Writing to a String can't fail.
        let _ = writeln!(out, "{} to {}\n", range.start().long(), range.end().long());
    }
    if report.is_empty() {
        out.push_str("No entries.\n");
        return out;
    }

    let mut rows = Vec::new();
    for group in &report.groups {
        rows.push((0, group.key.to_string(), group.total.to_string()));
        for subgroup in &group.subgroups {
            rows.push((INDENT, subgroup.key.to_string(), subgroup.total.to_string()));
        }
    }
    let total = report.total.to_string();
    // Names are ASCII (letters, digits, `-` and `_`) and times are too, so a
    // character is a column.
    let label_width = rows
        .iter()
        .map(|(indent, label, _)| indent + label.chars().count())
        .chain(Some("Total".len()))
        .max()
        .unwrap_or_default();
    let time_width = rows
        .iter()
        .map(|(_, _, time)| time.chars().count())
        .chain(Some(total.chars().count()))
        .max()
        .unwrap_or_default();

    for (indent, label, time) in &rows {
        let width = label_width - indent;
        let _ = writeln!(out, "{:indent$}{label:<width$}  {time:>time_width$}", "");
    }
    let rule = "─".repeat(label_width + 2 + time_width);
    let _ = writeln!(
        out,
        "{rule}\n{:<label_width$}  {total:>time_width$}",
        "Total"
    );
    if report.rounding != crate::Rounding::Exact {
        let _ = writeln!(out, "({})", report.rounding);
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::{Format, Grouping, Report, ReportOptions};
    use hourline_core::Timesheet;

    fn text(sheet: &str, options: &ReportOptions) -> String {
        Format::Text.render(&Report::build(&Timesheet::parse(sheet).unwrap(), options))
    }

    #[test]
    fn lines_up_labels_and_times() {
        let options = ReportOptions {
            grouping: Grouping::Client,
            then_by: Some(Grouping::Project),
            ..ReportOptions::default()
        };
        let output = text(
            "2026-11-02\n09:00-17:30 acme/website\n15m acme/app\n2026-11-03\n2h internal\n",
            &options,
        );
        assert_eq!(
            output,
            "Mon 2 Nov 2026 to Tue 3 Nov 2026\n\
             \n\
             acme             8h 45m\n\
             \x20 acme/app          15m\n\
             \x20 acme/website   8h 30m\n\
             internal         2h 00m\n\
             \x20 internal       2h 00m\n\
             ───────────────────────\n\
             Total           10h 45m\n"
        );
    }

    #[test]
    fn says_when_there_is_nothing_to_show() {
        assert_eq!(
            text("2026-11-02\n", &ReportOptions::default()),
            "No entries.\n"
        );
    }
}
