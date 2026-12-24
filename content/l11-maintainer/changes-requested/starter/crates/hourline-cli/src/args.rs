//! Reading the command line.

use hourline_core::{Date, Duration, ParseError};
use hourline_report::{Format, Grouping, Rounding};

use crate::error::CliError;
use crate::period::Period;

/// What `hourline help` prints.
pub const USAGE: &str = "\
Usage: hourline <command> [options] <timesheet>...

Commands:
  report    Total the time in the timesheets, grouped
  total     Print the total time in the timesheets
  check     Check the timesheets for mistakes and overlapping entries
  gaps      List the time between entries that nothing is logged against
  help      Show this message
  version   Show the version

Use - as a timesheet to read it from standard input.

Options for report and total:
  --by <grouping>        day, week, month, client, project (the default) or tag
  --then-by <grouping>   group each group again
  --format <format>      text (the default), markdown or csv
  --from <date>          leave out entries before this date (YYYY-MM-DD)
  --to <date>            leave out entries after this date
  --this-week, --last-week, --this-month, --last-month
                         only the entries in that week (Monday to Sunday)
                         or calendar month
  --project <name>       only this project, or every project of this client
  --tag <tag>            only the entries with this tag
  --round <duration>     round each entry to the nearest 15m, 6m, ...
  --round-up <duration>  round each entry up to 15m, 6m, ...

Options for gaps:
  --at-least <duration>  leave out gaps shorter than this
";

/// A command, read from the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// `hourline report`: the time grouped and rendered.
    Report(ReportArgs),
    /// `hourline total`: one line with the total.
    Total(ReportArgs),
    /// `hourline check`: look for mistakes without reporting.
    Check {
        /// The timesheets to check.
        files: Vec<String>,
    },
    /// `hourline gaps`: the time between entries.
    Gaps(GapsArgs),
    /// `hourline help`.
    Help,
    /// `hourline version`.
    Version,
}

/// The options `report` and `total` take.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportArgs {
    /// The timesheets to read, `-` for standard input.
    pub files: Vec<String>,
    /// `--by`.
    pub grouping: Grouping,
    /// `--then-by`.
    pub then_by: Option<Grouping>,
    /// `--format`.
    pub format: Format,
    /// `--this-week` and the like, or `--from` and `--to`.
    pub period: Option<Period>,
    /// `--project`.
    pub project: Option<String>,
    /// `--tag`.
    pub tag: Option<String>,
    /// `--round` or `--round-up`.
    pub rounding: Rounding,
}

/// The options `gaps` takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GapsArgs {
    /// The timesheets to read, `-` for standard input.
    pub files: Vec<String>,
    /// `--at-least`: gaps shorter than this are left out. Zero, the
    /// default, keeps them all.
    pub at_least: Duration,
}

impl Command {
    /// Reads `args`, not including the program's own name.
    pub fn parse<S: AsRef<str>>(args: &[S]) -> Result<Command, CliError> {
        let mut args = args.iter().map(AsRef::as_ref);
        let Some(name) = args.next() else {
            return Err(usage("no command given"));
        };
        match name {
            "report" => Ok(Command::Report(report_args(args)?)),
            "total" => Ok(Command::Total(report_args(args)?)),
            "check" => {
                let files: Vec<String> = args.map(str::to_string).collect();
                if let Some(option) = files.iter().find(|file| file.starts_with("--")) {
                    return Err(usage(&format!(
                        "`check` takes no options, only timesheets, not `{option}`"
                    )));
                }
                if files.is_empty() {
                    return Err(no_timesheet());
                }
                Ok(Command::Check { files })
            }
            "gaps" => Ok(Command::Gaps(gaps_args(args)?)),
            "help" | "--help" | "-h" => Ok(Command::Help),
            "version" | "--version" | "-V" => Ok(Command::Version),
            other => Err(usage(&format!("`{other}` is not a command"))),
        }
    }
}

/// Reads the options and timesheets after `report` or `total`.
fn report_args<'a>(mut args: impl Iterator<Item = &'a str>) -> Result<ReportArgs, CliError> {
    let mut parsed = ReportArgs::default();
    let mut from = None;
    let mut to = None;
    while let Some(arg) = args.next() {
        match arg {
            "--by" => parsed.grouping = value(&mut args, arg)?.parse().map_err(invalid)?,
            "--then-by" => parsed.then_by = Some(value(&mut args, arg)?.parse().map_err(invalid)?),
            "--format" => parsed.format = value(&mut args, arg)?.parse().map_err(invalid)?,
            "--from" => from = Some(date(value(&mut args, arg)?)?),
            "--to" => to = Some(date(value(&mut args, arg)?)?),
            "--this-week" => set_period(&mut parsed.period, Period::ThisWeek)?,
            "--last-week" => set_period(&mut parsed.period, Period::LastWeek)?,
            "--this-month" => set_period(&mut parsed.period, Period::ThisMonth)?,
            "--last-month" => set_period(&mut parsed.period, Period::LastMonth)?,
            "--project" => parsed.project = Some(value(&mut args, arg)?.to_string()),
            "--tag" => parsed.tag = Some(value(&mut args, arg)?.to_string()),
            "--round" => parsed.rounding = Rounding::Nearest(step(value(&mut args, arg)?)?),
            "--round-up" => parsed.rounding = Rounding::Up(step(value(&mut args, arg)?)?),
            option if option.starts_with("--") => {
                return Err(usage(&format!("`{option}` is not an option")));
            }
            file => parsed.files.push(file.to_string()),
        }
    }
    if from.is_some() || to.is_some() {
        set_period(&mut parsed.period, Period::Between { from, to })?;
    }
    if parsed.then_by == Some(parsed.grouping) {
        return Err(usage("`--then-by` must be different from `--by`"));
    }
    if parsed.files.is_empty() {
        return Err(no_timesheet());
    }
    Ok(parsed)
}

/// Reads the options and timesheets after `gaps`.
fn gaps_args<'a>(mut args: impl Iterator<Item = &'a str>) -> Result<GapsArgs, CliError> {
    let mut parsed = GapsArgs::default();
    while let Some(arg) = args.next() {
        match arg {
            "--at-least" => {
                let text = value(&mut args, arg)?;
                parsed.at_least = text.parse().map_err(|kind| CliError::Parse {
                    path: arg.to_string(),
                    source: ParseError::new(0, kind),
                })?;
            }
            option if option.starts_with("--") => {
                return Err(usage(&format!("`{option}` is not an option for `gaps`")));
            }
            file => parsed.files.push(file.to_string()),
        }
    }
    if parsed.files.is_empty() {
        return Err(no_timesheet());
    }
    Ok(parsed)
}

/// The value after `option`, or an error saying it is missing.
fn value<'a>(args: &mut impl Iterator<Item = &'a str>, option: &str) -> Result<&'a str, CliError> {
    args.next()
        .ok_or_else(|| usage(&format!("`{option}` needs a value after it")))
}

/// Sets the report's period, unless another option has already set one.
fn set_period(period: &mut Option<Period>, chosen: Period) -> Result<(), CliError> {
    if period.is_some() {
        return Err(usage(
            "give only one of --this-week, --last-week, --this-month, --last-month \
             and --from/--to",
        ));
    }
    *period = Some(chosen);
    Ok(())
}

/// A date given to `--from` or `--to`.
fn date(text: &str) -> Result<Date, CliError> {
    text.parse().map_err(invalid)
}

/// A rounding step: a duration of at least a minute.
fn step(text: &str) -> Result<Duration, CliError> {
    let step: Duration = text.parse().map_err(invalid)?;
    if step.is_zero() {
        return Err(usage("a rounding step must be at least 1m"));
    }
    Ok(step)
}

fn usage(message: &str) -> CliError {
    CliError::Usage(message.to_string())
}

fn invalid(error: impl std::fmt::Display) -> CliError {
    CliError::Usage(error.to_string())
}

fn no_timesheet() -> CliError {
    usage("no timesheet given: name one, or use - for standard input")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &str) -> Result<Command, CliError> {
        Command::parse(&args.split_whitespace().collect::<Vec<_>>())
    }

    fn report(args: &str) -> ReportArgs {
        match parse(args) {
            Ok(Command::Report(args)) => args,
            other => panic!("expected a report, got {other:?}"),
        }
    }

    #[test]
    fn reads_a_report_with_options() {
        let args = report("report --by week --then-by project --round-up 15m a.hours b.hours");
        assert_eq!(args.grouping, Grouping::Week);
        assert_eq!(args.then_by, Some(Grouping::Project));
        assert_eq!(args.rounding, Rounding::Up(Duration::from_minutes(15)));
        assert_eq!(args.files, ["a.hours", "b.hours"]);
    }

    #[test]
    fn reads_gaps_with_at_least() {
        match parse("gaps --at-least 15m a.hours") {
            Ok(Command::Gaps(args)) => {
                assert_eq!(args.files, ["a.hours"]);
                assert_eq!(args.at_least, Duration::from_minutes(15));
            }
            other => panic!("expected gaps, got {other:?}"),
        }
    }

    #[test]
    fn puts_from_and_to_together() {
        let args = report("report --to 2026-11-30 -");
        assert_eq!(
            args.period,
            Some(Period::Between {
                from: None,
                to: Some("2026-11-30".parse().unwrap())
            })
        );
    }

    #[test]
    fn refuses_two_periods() {
        assert!(matches!(
            parse("report --this-week --from 2026-11-01 -"),
            Err(CliError::Usage(_))
        ));
    }

    #[test]
    fn explains_what_is_wrong() {
        let message = |args| parse(args).unwrap_err().to_string();
        assert_eq!(message(""), "no command given");
        assert_eq!(message("report --by"), "`--by` needs a value after it");
        assert_eq!(message("report --colour -"), "`--colour` is not an option");
        assert_eq!(
            message("total"),
            "no timesheet given: name one, or use - for standard input"
        );
        assert_eq!(
            message("report --round 0m -"),
            "a rounding step must be at least 1m"
        );
        assert_eq!(message("export"), "`export` is not a command");
    }
}
