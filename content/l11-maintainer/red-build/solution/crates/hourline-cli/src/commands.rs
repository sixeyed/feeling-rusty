//! What each command does.

use std::fs;

use hourline_core::{Filter, Timesheet};
use hourline_report::{tag_totals, Format, Report, ReportOptions, TagTotal};

use crate::args::{Command, ReportArgs, USAGE};
use crate::error::CliError;
use crate::Io;

/// The name a timesheet read from standard input goes by in messages.
const STDIN_NAME: &str = "standard input";

/// Runs `command`.
pub(crate) fn execute(command: &Command, io: &mut Io<'_>) -> Result<(), CliError> {
    match command {
        Command::Report(args) => report(args, io),
        Command::Total(args) => total(args, io),
        Command::Check { files } => check(files, io),
        Command::Tags { files, format } => tags(files, *format, io),
        Command::Help => Ok(io.stdout.write_all(USAGE.as_bytes())?),
        Command::Version => Ok(writeln!(
            io.stdout,
            "hourline {}",
            env!("CARGO_PKG_VERSION")
        )?),
    }
}

/// `hourline report`: the report, in the format asked for.
fn report(args: &ReportArgs, io: &mut Io<'_>) -> Result<(), CliError> {
    let sheet = load_all(&args.files, io)?;
    let report = Report::build(&sheet, &options(args, io));
    io.stdout
        .write_all(args.format.render(&report).as_bytes())?;
    Ok(())
}

/// `hourline total`: the total, and the dates it covers when a period was
/// given.
fn total(args: &ReportArgs, io: &mut Io<'_>) -> Result<(), CliError> {
    let sheet = load_all(&args.files, io)?;
    let report = Report::build(&sheet, &options(args, io));
    match report.range {
        Some(range) if args.period.is_some() => writeln!(
            io.stdout,
            "{} from {} to {}",
            report.total,
            range.start().long(),
            range.end().long()
        )?,
        _ => writeln!(io.stdout, "{}", report.total)?,
    }
    Ok(())
}

/// `hourline check`: reads each timesheet, says how much is in it, and lists
/// any entries that overlap. Overlaps make the command fail, so that a
/// script or a pre-commit hook can stop on them.
fn check(files: &[String], io: &mut Io<'_>) -> Result<(), CliError> {
    let mut overlaps = 0;
    for file in files {
        let sheet = load(file, io)?;
        let name = display_name(file);
        writeln!(
            io.stdout,
            "{name}: {} on {}, {} in all",
            counted(sheet.len(), "entry", "entries"),
            counted(sheet.days(), "day", "days"),
            sheet.total()
        )?;
        for overlap in sheet.overlaps() {
            overlaps += 1;
            writeln!(
                io.stdout,
                "{name}: line {} overlaps line {} on {}",
                overlap.second.line,
                overlap.first.line,
                overlap.first.date.long()
            )?;
        }
    }
    match overlaps {
        0 => Ok(()),
        count => Err(CliError::Overlaps { count }),
    }
}

/// `hourline tags`: every tag in the timesheets, in alphabetical order, with
/// how many entries have it and their time.
fn tags(files: &[String], format: Format, io: &mut Io<'_>) -> Result<(), CliError> {
    let sheet = load_all(files, io)?;
    let totals = tag_totals(&sheet);
    let text = match format {
        Format::Text => tags_text(&totals),
        Format::Markdown => tags_markdown(&totals),
        #[cfg(feature = "csv")]
        Format::Csv => tags_csv(&totals),
    };
    io.stdout.write_all(text.as_bytes())?;
    Ok(())
}

/// The tags as a table for the terminal, its columns lined up:
///
/// ```text
/// #bug      2 entries  3h 15m
/// #review   1 entry      45m
/// ```
fn tags_text(totals: &[TagTotal]) -> String {
    if totals.is_empty() {
        return "no entries have tags\n".to_string();
    }
    let rows: Vec<(String, String, String)> = totals
        .iter()
        .map(|row| {
            (
                row.tag.to_string(),
                counted(row.entries, "entry", "entries"),
                row.total.to_string(),
            )
        })
        .collect();
    let width = |column: fn(&(String, String, String)) -> &String| {
        rows.iter().map(|row| column(row).len()).max().unwrap_or(0)
    };
    let (tags, counts, times) = (width(|r| &r.0), width(|r| &r.1), width(|r| &r.2));
    let mut out = String::new();
    for (tag, count, time) in &rows {
        out.push_str(&format!("{tag:<tags$}  {count:<counts$}  {time:>times$}\n"));
    }
    out
}

/// The tags as a Markdown table.
fn tags_markdown(totals: &[TagTotal]) -> String {
    let mut out = String::from("| Tag | Entries | Time | Hours |\n| --- | ---: | ---: | ---: |\n");
    for row in totals {
        out.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            row.tag,
            row.entries,
            row.total,
            row.total.decimal()
        ));
    }
    out
}

/// The tags as CSV, with the tag's name alone and the time in minutes and
/// decimal hours, as `--format csv` writes a report.
#[cfg(feature = "csv")]
fn tags_csv(totals: &[TagTotal]) -> String {
    let mut out = String::from("tag,entries,minutes,hours\n");
    for row in totals {
        out.push_str(&format!(
            "{},{},{},{}\n",
            row.tag.name(),
            row.entries,
            row.total.minutes(),
            row.total.decimal()
        ));
    }
    out
}

/// The report options the command line asks for.
fn options(args: &ReportArgs, io: &Io<'_>) -> ReportOptions {
    let (from, to) = match args.period {
        Some(period) => period.bounds(io.today),
        None => (None, None),
    };
    ReportOptions {
        grouping: args.grouping,
        then_by: args.then_by,
        rounding: args.rounding,
        filter: Filter {
            from,
            to,
            project: args.project.clone(),
            tag: args
                .tag
                .as_ref()
                .map(|tag| tag.trim_start_matches('#').to_string()),
        },
    }
}

/// Reads every timesheet in `files` into one.
fn load_all(files: &[String], io: &mut Io<'_>) -> Result<Timesheet, CliError> {
    let mut sheet = Timesheet::default();
    for file in files {
        sheet.extend(load(file, io)?);
    }
    Ok(sheet)
}

/// Reads one timesheet, from standard input when it is `-`.
fn load(file: &str, io: &mut Io<'_>) -> Result<Timesheet, CliError> {
    let read_error = |source| CliError::Read {
        path: display_name(file).to_string(),
        source,
    };
    let text = if file == "-" {
        let mut text = String::new();
        io.stdin.read_to_string(&mut text).map_err(read_error)?;
        text
    } else {
        fs::read_to_string(file).map_err(read_error)?
    };
    Timesheet::parse(&text).map_err(|source| CliError::Parse {
        path: display_name(file).to_string(),
        source,
    })
}

/// `count` and the noun for that many, such as "1 entry" or "2 entries".
fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// How a timesheet is named in messages.
fn display_name(file: &str) -> &str {
    if file == "-" {
        STDIN_NAME
    } else {
        file
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str], stdin: &str) -> (Result<(), CliError>, String) {
        let mut stdin = stdin.as_bytes();
        let mut stdout = Vec::new();
        let mut io = Io {
            stdin: &mut stdin,
            stdout: &mut stdout,
            today: "2026-11-04".parse().unwrap(),
        };
        let result = crate::run(args, &mut io);
        (result, String::from_utf8(stdout).unwrap())
    }

    #[test]
    fn check_lists_overlapping_entries_and_fails() {
        let (result, output) = run(
            &["check", "-"],
            "2026-11-02\n09:00-10:30 acme/website\n10:00-11:00 internal\n",
        );
        assert_eq!(
            output,
            "standard input: 2 entries on 1 day, 2h 30m in all\n\
             standard input: line 3 overlaps line 2 on Mon 2 Nov 2026\n"
        );
        assert_eq!(
            result.unwrap_err().to_string(),
            "found 1 pair of overlapping entries"
        );
    }

    #[test]
    fn names_the_timesheet_with_the_mistake() {
        let (result, _) = run(&["total", "-"], "2026-11-02\n1h Acme\n");
        assert_eq!(
            result.unwrap_err().to_string(),
            "standard input: line 2: `Acme` is not a project: use lower-case letters, digits, \
             `-` and `_`, as in `client/project`"
        );
    }

    #[test]
    fn says_which_file_cannot_be_read() {
        let (result, _) = run(&["total", "no-such-file.hours"], "");
        let message = result.unwrap_err().to_string();
        assert!(
            message.starts_with("cannot read no-such-file.hours: "),
            "{message}"
        );
    }

    #[test]
    fn total_names_its_dates_when_given_a_period() {
        let (_, output) = run(&["total", "--this-month", "-"], "2026-11-02\n1h internal\n");
        assert_eq!(output, "1h 00m from Sun 1 Nov 2026 to Mon 30 Nov 2026\n");
    }
}
