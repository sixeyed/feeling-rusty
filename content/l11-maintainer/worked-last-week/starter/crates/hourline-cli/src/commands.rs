//! What each command does.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use hourline_core::{Filter, Timesheet};
use hourline_report::{Report, ReportOptions};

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
    stdin_once(files)?;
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

/// Refuses `-` given more than once, as standard input can be read only once.
fn stdin_once(files: &[String]) -> Result<(), CliError> {
    if files.iter().filter(|file| *file == "-").count() > 1 {
        return Err(CliError::Usage(
            "give `-` only once: standard input can be read only once".to_string(),
        ));
    }
    Ok(())
}

/// Reads every timesheet in `files` into one.
fn load_all(files: &[String], io: &mut Io<'_>) -> Result<Timesheet, CliError> {
    stdin_once(files)?;
    let mut sheet = Timesheet::default();
    for (index, file) in files.iter().enumerate() {
        // A timesheet named twice, as `*.hours` and a name typed out can be,
        // is counted once.
        if files[..index].contains(file) {
            continue;
        }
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
        read_text(io.stdin, 0)
    } else if Path::new(file).is_dir() {
        Err(io::Error::other("it is a folder, not a timesheet"))
    } else {
        File::open(file).and_then(|mut opened| {
            let size = opened.metadata().map_or(0, |metadata| metadata.len());
            read_text(&mut opened, usize::try_from(size).unwrap_or(0))
        })
    }
    .map_err(read_error)?;
    Timesheet::parse(&text).map_err(|source| CliError::Parse {
        path: display_name(file).to_string(),
        source,
    })
}

/// Reads all of `source` as text, a line at a time, so that a line that
/// isn't UTF-8 can be named in the error. `size` is how many bytes to make
/// room for at the start, when that is known.
fn read_text(source: &mut dyn Read, size: usize) -> io::Result<String> {
    let mut text = String::with_capacity(size);
    let mut line = Vec::new();
    let mut number = 1;
    let mut byte = [0];
    loop {
        match source.read(&mut byte) {
            Ok(0) => break,
            Ok(_) => {
                line.push(byte[0]);
                if byte[0] == b'\n' {
                    push_line(&mut text, &mut line, number)?;
                    number += 1;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    push_line(&mut text, &mut line, number)?;
    Ok(text)
}

/// Adds `line` to `text` and empties it, unless it isn't UTF-8.
fn push_line(text: &mut String, line: &mut Vec<u8>, number: usize) -> io::Result<()> {
    let utf8 = std::str::from_utf8(line).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("line {number} is not UTF-8 text"),
        )
    })?;
    text.push_str(utf8);
    line.clear();
    Ok(())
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
        let (result, _) = run(&["total", "-"], "2026-11-02\n1h acme!\n");
        assert_eq!(
            result.unwrap_err().to_string(),
            "standard input: line 2: `acme!` is not a project: use letters, digits, `-` and `_`, \
             as in `client/project`"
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

    #[test]
    fn refuses_standard_input_twice() {
        for args in [["total", "-", "-"], ["check", "-", "-"]] {
            let (result, _) = run(&args, "2026-11-02\n1h internal\n");
            assert_eq!(
                result.unwrap_err().to_string(),
                "give `-` only once: standard input can be read only once"
            );
        }
    }

    #[test]
    fn names_the_line_that_is_not_utf8() {
        let mut stdin: &[u8] = b"2026-11-02\n1h internal Caf\xe9\n";
        let mut stdout = Vec::new();
        let mut io = Io {
            stdin: &mut stdin,
            stdout: &mut stdout,
            today: "2026-11-04".parse().unwrap(),
        };
        assert_eq!(
            crate::run(&["total", "-"], &mut io)
                .unwrap_err()
                .to_string(),
            "cannot read standard input: line 2 is not UTF-8 text"
        );
    }

    #[test]
    fn counts_a_timesheet_named_twice_once() {
        let sample = concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/november.hours");
        let (_, once) = run(&["total", sample], "");
        let (_, twice) = run(&["total", sample, sample], "");
        assert_eq!(once, "46h 45m\n");
        assert_eq!(twice, once);
    }

    #[test]
    fn says_a_folder_is_not_a_timesheet() {
        let folder = env!("CARGO_MANIFEST_DIR");
        let (result, _) = run(&["total", folder], "");
        assert_eq!(
            result.unwrap_err().to_string(),
            format!("cannot read {folder}: it is a folder, not a timesheet")
        );
    }
}
