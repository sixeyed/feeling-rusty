<!-- stage: core -->
A bisect is only as good as the test that drives it. It needs one answer per commit, good or bad, and it needs the answer for the right reason: this bug, not some other change. So the test has three jobs. It must fail on `main` with a failed assertion. It must pass on `v0.4.0`. And it must build on every commit in between, which means it can use only what was public in 0.4.0. `hourline_cli::run` and `Io` have been there all along, and they're how `tests/cli.rs` drives the command, so the reporter's own command line becomes the test:

```rust
//! Reproduces issue #131: `hourline total --project acme` counted the hours
//! of another client whose name starts with `acme`.

use hourline_cli::{run, Io};

/// The reporter's week, cut down to four entries.
const WEEK: &str = "\
2026-11-09 Mon
09:00-12:30  acme/website     Checkout fixes
13:30-15:00  acme-labs/kiosk  Menu screen      #design
2026-11-10 Tue
2h           acme/app         Release
1h           internal         Planning
";

/// Runs the command on `stdin` and returns what it printed.
fn hourline(args: &[&str], stdin: &str) -> String {
    let mut stdin = stdin.as_bytes();
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: "2026-11-13".parse().expect("a date"),
    };
    run(args, &mut io).expect("the command runs");
    String::from_utf8(stdout).expect("UTF-8 output")
}

#[test]
fn a_clients_total_counts_only_that_clients_projects() {
    assert_eq!(
        hourline(&["total", "--project", "acme", "-"], WEEK),
        "5h 30m\n"
    );
}
```

On `main` it fails with `left: "7h 00m\n"` and `right: "5h 30m\n"`, the reporter's numbers exactly, and on `v0.4.0` it passes. Notice what it doesn't do: it doesn't guess at the cause, and it doesn't name a function inside a crate. A test that called something added since 0.4.0 wouldn't build on the old commits, and a bisect would count every one of them as bad.

The tempting shortcut is to skip the test and read `git log -p v0.4.0..main` instead. With forty-nine small commits that can work, but it means reading every diff with the bug in mind and hoping to recognise it. The test turns the question into one a machine can answer, and you'll want it again in the next two stages: as the bisect's judge, and as the fix's regression test.

<!-- stage: stretch1 -->
Forty-nine commits between a good end and a bad end take at most six tries to search, because each try halves what's left: 49, 24, 12, 6, 3, 2, 1. Here is the whole search, as `git bisect run` printed it (the test output between the lines is left out):

```
$ git bisect start main v0.4.0
Bisecting: 24 revisions left to test after this (roughly 5 steps)
[c044f11c1aee6fc515125be7ca2427c64ba3b02e] ci: Name the test step so the checks list reads well (#132)
$ git bisect run cargo test --test repro
Bisecting: 11 revisions left to test after this (roughly 4 steps)
[ff2284b10544403f38b40f290ced76e010fe2df1] core: Test DateRange::intersect with a range inside another (#87)
Bisecting: 5 revisions left to test after this (roughly 3 steps)
[16559bca2d28b2ac94050ca96f334cf22d463d26] cli: Refuse --round and --round-up together (#61)
Bisecting: 2 revisions left to test after this (roughly 2 steps)
[e9678ffad092500f8a798988f0b1808befa28460] core: Read project names in any case (#86)
Bisecting: 0 revisions left to test after this (roughly 1 step)
[647a429829eebe2981d8317824f1a9f8d4633896] docs: Say how --project picks out a client (#84)
e9678ffad092500f8a798988f0b1808befa28460 is the first bad commit
commit e9678ffad092500f8a798988f0b1808befa28460
Author: Olga Varga <ovarga@example.org>
Date:   Mon Nov 2 11:16:00 2026 +0100

    core: Read project names in any case (#86)
...
bisect found first bad commit
$ git bisect reset
```

So `COMMIT.txt` holds `86`. The same search by hand is `git bisect good` or `git bisect bad` after each `cargo test --test repro`. `git bisect log` prints what you've said so far, and `git bisect replay` can play a saved log back if you get one wrong.

Look at what the subject says: reading project names in any case. Nothing about totals or clients. Now look at what else was on offer. The reporter built `main` on 12 November, so only commits from before then are suspects, and six of those change the code `--project` goes through: #67 refuses it given twice, #79 refuses a pattern that can't be a project, #86 reads capitals, #62 changes the order a client's projects are listed in, #68 rewrites `Filter::matches` around a new `left_out_by`, and #91 reads `acme/` as `acme`. Three of them came after #86 and before the build, and #68's diff is as big as #86's. Any of them could have been it, and the only way to tell from the outside is to read every diff with the bug in mind. Bisecting doesn't care what a commit says. It only asks the test.

The runner's checks run on whatever is checked out, so in the middle of a bisect some of them go red, and some old commits don't build their test files at all. `git bisect reset` puts `main` back, and the checks with it.

<!-- stage: stretch2 -->
`git show e9678ff` shows what #86 set out to do: let a timesheet write `Acme/Website`, and read it as `acme/website`. It rebuilt `Project` around one lower-case string, `text`, with the position of its `/`. The changelog promises the feature to users, and `CONTRIBUTING.md` says to keep the public API compatible. Reverting it would take the feature away, and the case test in `tests/stretch2.rs` fails if you do.

The mistake is one line in `matches`. A pattern without a `/` names a client, and the new code checks that the whole name starts with it:

```rust
self.text.starts_with(&pattern)
```

`acme/website` starts with `acme`, as intended, but so do `acme-labs/kiosk`, `acmecorp/app` and, for the pattern `int`, `internal`. 0.4.0 compared the client, or the project's own name when it has none, with the pattern, and that's the fix:

```rust
pub fn matches(&self, pattern: &str) -> bool {
    let pattern = pattern.to_ascii_lowercase();
    if pattern.contains('/') {
        self.text == pattern
    } else {
        self.client_or_name() == pattern
    }
}
```

The crate's own test, `matches_a_client_or_one_project`, passed on the broken code, because no project in it had a name that started with another's. That's how the bug got through review. A unit test beside it with `acme-labs/kiosk` and `internal` closes the gap, and `tests/repro.rs` guards the behaviour users see. The stage's `regression` check proves the second: it fails on the repository as you found it and passes on yours.

A changelog bullet under `### Fixed`, such as "`--project acme` no longer counts the projects of other clients whose names start with `acme`, such as `acme-labs` (#131)", and one commit with the fix and `tests/repro.rs` (`core: Match a client's name in full in --project (#131)`) finish it to `CONTRIBUTING.md`.

<!-- stage: stretch3 -->
"Slower" has to become a number that doesn't depend on the machine. The reporter's `strace` gives you the right one: calls to `read`. A reader of your own, passed in as `Io::stdin`, counts them:

```rust
//! Reading a timesheet shouldn't take a `read` call per byte.

use std::io::{self, Read};

use hourline_cli::{run, Io};

/// A source of bytes that counts how many times it is read from.
struct CountingReader<'a> {
    bytes: &'a [u8],
    reads: usize,
}

impl Read for CountingReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.reads += 1;
        self.bytes.read(buf)
    }
}

#[test]
fn reading_a_timesheet_takes_a_handful_of_reads() {
    let mut text = String::new();
    for day in 1..=28 {
        text += &format!("2026-02-{day:02}\n");
        for _ in 0..20 {
            text += "1h  acme/website  Header layout  #design\n";
        }
    }
    let mut stdin = CountingReader { bytes: text.as_bytes(), reads: 0 };
    let mut stdout = Vec::new();
    let mut io = Io {
        stdin: &mut stdin,
        stdout: &mut stdout,
        today: "2026-03-02".parse().expect("a date"),
    };
    run(&["total", "-"], &mut io).expect("the command runs");
    assert!(stdin.reads < 100, "{} reads for {} bytes", stdin.reads, text.len());
}
```

On `v0.4.0` it counts 12 reads for 23,268 bytes, and on `main` 23,269: one per byte. Then the script, so that a commit that doesn't build is skipped rather than called bad:

```sh
#!/bin/sh
# Exit 125 (skip) when the commit doesn't build; otherwise run the test.
cargo build --tests --quiet || exit 125
cargo test --test slow
```

The bad end is `main` as you found it, `ba0d95a`, not `main` now: your own commits since then aren't suspects, and naming the old tip keeps the search the same however many of them there are. With your fix committed, this is how it went (most of each test run is left out):

```
$ git bisect start ba0d95a v0.4.0
Bisecting: 24 revisions left to test after this (roughly 5 steps)
[c044f11c1aee6fc515125be7ca2427c64ba3b02e] ci: Name the test step so the checks list reads well (#132)
$ git bisect run ./slow-check.sh
...
Bisecting: 12 revisions left to test after this (roughly 4 steps)
[a9c71d3a130168e4967ac59be893dd6307fa70bb] core: Give the digit reader a name that says what it does (#144)
running './slow-check.sh'
error[E0432]: unresolved import `crate::parse::digits`
...
error: could not compile `hourline-core` (lib) due to 1 previous error
Bisecting: 12 revisions left to test after this (roughly 4 steps)
[ba06ad033b9286fe72b3b4b1f635e9bbbf22daac] core: Test that entries which only touch don't overlap (#142)
...
Bisecting: 6 revisions left to test after this (roughly 3 steps)
[8e498a82e68935ce7864e496d319ed67a2879c31] docs: Say how to run one crate's tests (#149)
...
Bisecting: 3 revisions left to test after this (roughly 2 steps)
[26d5ae2c88146d0fe91c2b0a308b184e9b711af4] cli: Name the line that isn't UTF-8 in a timesheet (#146)
...
Bisecting: 1 revision left to test after this (roughly 1 step)
[c021603fa8a4288f6749ce912ade53764e2ca2d8] report: Work out the text table's column widths in one place (#143)
running './slow-check.sh'
error[E0583]: file not found for module `widths`
...
error: could not compile `hourline-report` (lib) due to 1 previous error
Bisecting: 1 revision left to test after this (roughly 1 step)
[c193286ecb87a8e790447b5cf11ef33656b8a921] core: Fix the build after #143 and #144 (#145)
...
26d5ae2c88146d0fe91c2b0a308b184e9b711af4 is the first bad commit
    cli: Name the line that isn't UTF-8 in a timesheet (#146)
```

So `SLOW_COMMIT.txt` holds `146`. The second commit it picks, #144, doesn't build, so the script exits with 125 and git tries #142, near it, instead. Later #143 doesn't build either, and git tries #145. With plain `git bisect run cargo test --test slow`, the 101 from the failed build counts as bad, and the search ends on #143, the first commit that doesn't build: an answer about the build, not the reading. The subject of #145 names the two broken commits, so `git bisect skip` for both of them before `git bisect run cargo test --test slow` works too.

The changelog wouldn't have told you. The slowness was reported on 17 December, after the last commit, so every commit is a suspect, and #74, #146, #83, #89 and #94 all change how a timesheet is read, and #94 is even about how a big file is read. #146 reads input one byte per `read` call, to number the line that isn't UTF-8. On a `File`, which has no buffer, that's a system call per byte. `BufReader`, or `read_to_end` and then finding the line, would keep the new message without the cost.
