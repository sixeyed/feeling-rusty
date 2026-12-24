//! What every stage checks about the callers: the crates under `callers/`
//! are as their authors wrote them, and they still build against
//! hourline-core and give the answers they gave against 0.4.0.

use std::fs;
use std::path::{Path, PathBuf};

use hourline_core::{Date, DateRange, Duration, Filter, Timesheet, Weekday};

/// Every file under `callers/`, with a fingerprint of what it holds.
const CALLERS: &[(&str, u64)] = &[
    ("README.md", 0xc4b0_4800_edd8_b56d),
    ("billsmith/Cargo.toml", 0xfc6a_1dc4_9e94_6bcf),
    ("billsmith/src/lib.rs", 0x7ece_20f5_fa2f_c2a3),
    ("billsmith/src/rules.rs", 0x2fb3_7be1_d618_ae09),
    ("weekboard/Cargo.toml", 0x593d_963c_8c6f_66ac),
    ("weekboard/src/lib.rs", 0xe04a_d35f_64b0_944c),
];

/// The lines in the root `Cargo.toml` that build the callers.
const DEV_DEPENDENCIES: &[&str] = &[
    r#"billsmith = { path = "callers/billsmith" }"#,
    r#"weekboard = { path = "callers/weekboard" }"#,
];

const NOT_YOURS: &str = "The crates under callers/ stand for code in other people's \
    repositories, which you can't change: hourline-core has to change so that they build \
    and work as they are. `git diff -- callers Cargo.toml` shows what changed, and \
    `git checkout -- callers Cargo.toml` puts it back.";

/// FNV-1a, 64 bits, over the text with `\r\n` read as `\n`, so a checkout that
/// changed the line endings still matches.
fn fingerprint(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut bytes = bytes.iter().peekable();
    while let Some(&byte) = bytes.next() {
        if byte == b'\r' && bytes.peek() == Some(&&b'\n') {
            continue;
        }
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The files under `dir`, as paths relative to `root`, leaving out what a
/// build or the operating system leaves behind.
fn files_under(root: &Path, dir: &Path, found: &mut Vec<String>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()));
    for entry in entries {
        let path = entry.expect("a directory entry").path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if name == "target" || name == "Cargo.lock" || name == ".DS_Store" {
            continue;
        }
        if path.is_dir() {
            files_under(root, &path, found);
        } else {
            let relative = path.strip_prefix(root).expect("a path under callers/");
            found.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// Fails unless every file under `callers/` is exactly as it was, none is
/// missing and none has been added, and the root package still builds the
/// callers from there.
pub fn callers_are_untouched() {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let callers = workspace.join("callers");

    let mut found = Vec::new();
    files_under(&callers, &callers, &mut found);
    found.sort();
    let mut expected: Vec<String> = CALLERS.iter().map(|(path, _)| path.to_string()).collect();
    expected.sort();
    assert_eq!(
        found, expected,
        "the files under callers/ aren't the ones their authors wrote. {NOT_YOURS}"
    );

    for (path, hash) in CALLERS {
        let bytes = fs::read(callers.join(path)).expect("a file under callers/");
        assert!(
            fingerprint(&bytes) == *hash,
            "callers/{path} has been changed. {NOT_YOURS}"
        );
    }

    let manifest = fs::read_to_string(workspace.join("Cargo.toml")).expect("Cargo.toml");
    let lines: Vec<String> = manifest
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    for wanted in DEV_DEPENDENCIES {
        assert!(
            lines.iter().any(|line| line == wanted),
            "Cargo.toml no longer has `{wanted}` under [dev-dependencies], so the tests \
             aren't building the callers from callers/. {NOT_YOURS}"
        );
    }
    assert!(
        !manifest.contains("[patch"),
        "Cargo.toml has a [patch] table, which could build something else in the callers' \
         place. {NOT_YOURS}"
    );
}

/// A fortnight of one person's time, with some of it not to be billed.
const SHEET: &str = "\
2026-11-02 Mon
09:00-10:20  acme/website  Header layout  #design
10:20-10:40  acme/website  Call about the header  #unbilled
1h           internal      Planning
14:00-15:50  acme/app      Checkout
2026-11-03 Tue
2h           acme/app      Checkout  #review
30m          bramble/api   Webhooks
2026-11-09 Mon
45m          acme/website  Fixes
";

/// A second person's week, for an invoice that combines the two.
const SECOND_SHEET: &str = "\
2026-11-04 Wed
1h30m        acme/app      Checkout tests
2026-11-01 Sun
15m          acme/app      Release notes
";

fn date(text: &str) -> Date {
    text.parse().expect("a date")
}

fn minutes(minutes: u32) -> Duration {
    Duration::from_minutes(minutes)
}

/// Fails unless both callers give, against today's hourline-core, the
/// answers they gave against 0.4.0. That they build at all is the first
/// half of it: this file doesn't compile if either of them doesn't.
pub fn callers_still_work() {
    let sheet = Timesheet::parse(SHEET).expect("the callers' timesheet");
    let november = DateRange::month_of(date("2026-11-01"));

    // billsmith: an invoice, with clock time billed in quarter hours.
    let invoice = billsmith::invoice(&sheet, "acme", november);
    assert_eq!(
        invoice,
        [
            billsmith::Line {
                project: "acme/app".to_string(),
                time: minutes(240),
            },
            billsmith::Line {
                project: "acme/website".to_string(),
                time: minutes(135),
            },
        ],
        "billsmith's invoice for acme in November has changed"
    );
    let unbilled_call = &sheet.entries()[1];
    assert_eq!(billsmith::billed(unbilled_call), minutes(30));
    assert_eq!(
        billsmith::for_client(&sheet, "acme", november).len(),
        5,
        "billsmith's entries for acme, billable or not"
    );
    assert_eq!(
        billsmith::covers(&sheet).map(|range| range.to_string()),
        Some("2026-11-02..2026-11-09".to_string())
    );
    let second = Timesheet::parse(SECOND_SHEET).expect("the second timesheet");
    let combined = billsmith::combine(&[sheet.clone(), second]);
    let dates: Vec<String> = combined
        .entries()
        .iter()
        .map(|entry| entry.date.to_string())
        .collect();
    assert_eq!(
        dates,
        [
            "2026-11-01",
            "2026-11-02",
            "2026-11-02",
            "2026-11-02",
            "2026-11-02",
            "2026-11-03",
            "2026-11-03",
            "2026-11-04",
            "2026-11-09",
        ],
        "billsmith's combined timesheet isn't in date order"
    );

    // weekboard: one week of acme's time, day by day.
    let acme = Filter::new().project("acme");
    let week = weekboard::week(&sheet, date("2026-11-02"), &acme);
    let lines: Vec<usize> = week.entries().iter().map(|entry| entry.line).collect();
    assert_eq!(lines, [2, 3, 5, 7], "weekboard's week of acme's time");
    let days = weekboard::by_day(&week);
    assert_eq!(days[0], minutes(210), "Monday's time on weekboard");
    assert_eq!(days[1], minutes(120), "Tuesday's time on weekboard");
    assert!(days[2..].iter().all(|day| day.is_zero()));
    let headings: Vec<&str> = Weekday::ALL
        .iter()
        .map(|day| weekboard::heading(*day))
        .collect();
    assert_eq!(headings, ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]);
    assert_eq!(weekboard::caption(&Filter::new()), "everything");
    assert_eq!(
        weekboard::caption(&acme.clone().tag("review")),
        "acme, #review"
    );
    assert_eq!(
        weekboard::footer(&sheet),
        "Mon 2 Nov 2026 to Mon 9 Nov 2026"
    );
    assert_eq!(
        weekboard::footer(&Timesheet::default()),
        "nothing logged yet"
    );
}
