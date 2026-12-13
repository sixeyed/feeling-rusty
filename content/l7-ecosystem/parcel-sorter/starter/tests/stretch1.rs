mod common;

use common::{capture_log, depot, parcel, Line};
use log::{Level, LevelFilter};

fn at(lines: &[Line], level: Level) -> Vec<&Line> {
    lines.iter().filter(|line| line.level == level).collect()
}

fn all_lines(lines: &[Line]) -> String {
    let all: Vec<String> = lines
        .iter()
        .map(|line| format!("    {} {}", line.level, line.message))
        .collect();
    if all.is_empty() {
        "    (nothing)".to_string()
    } else {
        all.join("\n")
    }
}

#[test]
fn at_info_a_batch_logs_one_summary_line() {
    let mut sorter = depot();
    let parcels = [
        parcel("P2001", "LS6 1AA", 900),
        parcel("P2002", "HG1 2BB", 12_000),
        parcel("P2003", "YO8 9ZZ", 26_000),
    ];
    let (_, lines) = capture_log(LevelFilter::Info, || sorter.sort(&parcels));
    let info = at(&lines, Level::Info);
    assert!(
        info.len() == 1
            && info[0]
                .message
                .starts_with("sorted 3 parcels: 3 in bays, 0 set aside"),
        "at info, a batch should log its summary and nothing else; the sorter logged:\n{}",
        all_lines(&lines)
    );
    assert!(
        at(&lines, Level::Warn).is_empty(),
        "nothing was set aside, so nothing should be at warn; the sorter logged:\n{}",
        all_lines(&lines)
    );
}

#[test]
fn at_info_set_aside_parcels_are_counted_and_still_warned_about() {
    let mut sorter = depot();
    let parcels = [
        parcel("P2011", "LS6 1AA", 900),
        parcel("P2012", "ZE2 9AA", 1_000),
        parcel("P2013", "BD3 0AB", 0),
        parcel("P2014", "HG1 2BB", 12_000),
    ];
    let (_, lines) = capture_log(LevelFilter::Info, || sorter.sort(&parcels));
    let info = at(&lines, Level::Info);
    assert!(
        info.len() == 1
            && info[0]
                .message
                .starts_with("sorted 4 parcels: 2 in bays, 2 set aside"),
        "at info, a batch should log its summary and nothing else; the sorter logged:\n{}",
        all_lines(&lines)
    );
    let warn = at(&lines, Level::Warn);
    assert_eq!(warn.len(), 2, "the sorter logged:\n{}", all_lines(&lines));
    assert!(
        warn[0].message.contains("P2012"),
        "the sorter logged:\n{}",
        all_lines(&lines)
    );
    assert!(
        warn[1].message.contains("P2013"),
        "the sorter logged:\n{}",
        all_lines(&lines)
    );
}

#[test]
fn no_line_at_any_level_has_a_customers_address() {
    let mut sorter = depot();
    let parcels = [
        parcel("P2021", "LS6 1AA", 900),
        parcel("P2022", "ZE2 9AA", 1_000),
        parcel("P2023", "BD3 0AB", 45_000),
        parcel("P2024", "HG1 2BB", 22_000),
        parcel("P2025", "", 500),
    ];
    let (_, lines) = capture_log(LevelFilter::Trace, || sorter.sort(&parcels));
    assert!(!lines.is_empty(), "the sorter logged nothing at all");
    for each in &parcels {
        for line in &lines {
            assert!(
                !line.message.contains(&each.address) && !line.message.contains("Example Street"),
                "this {} line has a customer's address in it:\n    {}",
                line.level,
                line.message
            );
        }
    }
}

#[test]
fn the_load_report_is_logged_at_debug_after_each_batch() {
    let mut sorter = depot();
    let parcels = [
        parcel("P2031", "LS6 1AA", 900),
        parcel("P2032", "LS7 2AA", 1_900),
        parcel("P2033", "HG1 2BB", 12_000),
        parcel("P2034", "YO8 9ZZ", 26_000),
    ];
    let (_, lines) = capture_log(LevelFilter::Debug, || sorter.sort(&parcels));
    let report = sorter.load_report();
    assert_eq!(report, "A3 2, C1 1, HV 1");
    assert_eq!(
        at(&lines, Level::Debug)
            .iter()
            .filter(|line| line.message.contains(&report))
            .count(),
        1,
        "one debug line should have the load report, {report}; the sorter logged:\n{}",
        all_lines(&lines)
    );
}

#[test]
fn the_load_report_is_not_built_when_nobody_reads_it() {
    let mut sorter = depot();
    let parcels = [
        parcel("P2041", "LS6 1AA", 900),
        parcel("P2042", "BD3 0AB", 2_000),
    ];
    let (bays, _) = capture_log(LevelFilter::Info, || sorter.sort(&parcels));
    assert_eq!(bays.len(), 2);
    assert_eq!(
        sorter.reports_built(),
        0,
        "with debug off, nobody reads the load report, so it shouldn't be built"
    );
}
