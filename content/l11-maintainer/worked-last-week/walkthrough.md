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

The tempting shortcut is to skip the test and read `git log -p v0.4.0..main` instead. With forty small commits that can work, but it means reading every diff with the bug in mind and hoping to recognise it. The test turns the question into one a machine can answer, and you'll want it again in the next two stages: as the bisect's judge, and as the fix's regression test.

<!-- stage: stretch1 -->
Forty commits between a good end and a bad end take at most six tries to search, because each try halves what's left: 40, 20, 10, 5, 3, 2, 1. Here is the whole search, as `git bisect run` printed it (the test output between the lines is left out):

```
$ git bisect start main v0.4.0
Bisecting: 19 revisions left to test after this (roughly 4 steps)
[5d67bdcc796f160e10110958f1958d076389e572] core: Add Timesheet::tags (#133)
$ git bisect run cargo test --test repro
Bisecting: 9 revisions left to test after this (roughly 3 steps)
[b5e530e899a1fd5cf8f251801d08fe968fb0b4f9] report: Accept plural groupings such as --by weeks (#130)
Bisecting: 4 revisions left to test after this (roughly 2 steps)
[806a4a30ef7dc9a0a2b00cc49eec54e14a48d0dd] cli: Refuse --round and --round-up together (#61)
Bisecting: 2 revisions left to test after this (roughly 1 step)
[38a9f814eb2fa3b2e1c63bc4afe7d3e35675667c] docs: Say how --project picks out a client (#84)
Bisecting: 0 revisions left to test after this (roughly 1 step)
[eb25d63471ffd6ec41e7b4b9e6fed39a349765fc] core: Say how Timesheet::projects orders them (#58)
Bisecting: 0 revisions left to test after this (roughly 0 steps)
[29745ca801683b1f4288a935b7957734306e23a3] core: Read project names in any case (#86)
29745ca801683b1f4288a935b7957734306e23a3 is the first bad commit
commit 29745ca801683b1f4288a935b7957734306e23a3
Author: Olga Varga <ovarga@example.org>
Date:   Mon Nov 2 11:16:00 2026 +0100

    core: Read project names in any case (#86)
...
bisect found first bad commit
$ git bisect reset
```

So `COMMIT.txt` holds `86`. The same search by hand is `git bisect good` or `git bisect bad` after each `cargo test --test repro`. `git bisect log` prints what you've said so far, and `git bisect replay` can play a saved log back if you get one wrong.

Look at what the subject says: reading project names in any case. Nothing about `--project`, totals or clients. That's typical. The commit that breaks something rarely says so, which is why reading subjects with `git log --oneline` is a poor way to find it. A few of the forty mention projects or `--project`, and the one that names `--project` in its subject (#84) only changes the README. Bisecting doesn't care what a commit says. It only asks the test.

The runner's checks run on whatever is checked out, so in the middle of a bisect some of them go red, and some old commits don't build their test files at all. `git bisect reset` puts `main` back, and the checks with it.

<!-- stage: stretch2 -->
`git show 29745ca` shows what #86 set out to do: let a timesheet write `Acme/Website`, and read it as `acme/website`. It rebuilt `Project` around one lower-case string, `text`, with the position of its `/`. The changelog promises the feature to users, and `CONTRIBUTING.md` says to keep the public API compatible. Reverting it would take the feature away, and the case test in `tests/stretch2.rs` fails if you do.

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

With your fix from the last stage committed on `main`, this is how it went (most of each test run is left out):

```
$ git bisect start main v0.4.0
Bisecting: 20 revisions left to test after this (roughly 4 steps)
[5d67bdcc796f160e10110958f1958d076389e572] core: Add Timesheet::tags (#133)
$ git bisect run ./slow-check.sh
...
Bisecting: 10 revisions left to test after this (roughly 3 steps)
[a1efa0da10631c1aa5406fef23620538af4b5238] core: Give the digit reader a name that says what it does (#144)
running './slow-check.sh'
error[E0432]: unresolved import `crate::parse::digits`
...
error: could not compile `hourline-core` (lib) due to 1 previous error
Bisecting: 9 revisions left to test after this (roughly 3 steps)
[64a0fb809f5557b57880b4cf55b488a167a278d8] core: Fix the build after #143 and #144 (#145)
...
0ff1c3c27b737d252a0eaba5efaf7211763e6e97 is the first bad commit
    cli: Name the line that isn't UTF-8 in a timesheet (#148)
```

So `SLOW_COMMIT.txt` holds `148`. The second commit it picks, #144, doesn't build, so the script exits with 125 and git tries #145, next to it, instead. With plain `git bisect run cargo test --test slow`, the 101 from the failed build counts as bad, and the search ends on #143, the first commit that doesn't build: an answer about the build, not the reading. #148 reads input one byte per `read` call, to number the line that isn't UTF-8. On a `File`, which has no buffer, that's a system call per byte. `BufReader`, or `read_to_end` and then finding the line, would keep the new message without the cost.
