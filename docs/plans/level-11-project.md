# hourline: the Level 11 project

Eight Level 11 challenges (orders 20 to 90) share one fictional project, `hourline`, seen at different points in its life. This page says what it is, how it is laid out, what its public API is, and which challenge plants what where, so that the challenges don't collide. Each task that adds a challenge adds its row to the table at the end.

The canonical copy is **Your first issue's starter with its solution laid over it**: `content/l11-maintainer/first-issue/starter/` plus `solution/`. That is hourline 0.4.0 with issue #121 fixed and the tree clippy-clean. Start a new challenge from that copy, then move it forwards or backwards in time and plant your problem. Leave out what belongs to Your first issue alone: `ISSUES.md`, the answer files (`ISSUE.txt`, `CRATE.txt`, `FUNCTION.txt`) and its stage tests (`tests/stretch1.rs` to `tests/stretch3.rs`, `tests/regression.rs`).

## What it does

hourline reads timesheets kept as plain text and reports on them: hours by project for an invoice, by week for a timesheet system, by tag to see where the reviews went. A timesheet is a date line followed by that day's entries:

```
2026-11-02 Mon
09:00-10:30  acme/website   Header layout   #design
1h15m        internal       Planning
```

An entry's time is a clock span (`09:00-10:30`) or an amount (`1h30m`, `2h`, `45m`, `1:30`, `1.5h`); then a project (`client/project` or a bare name such as `internal`); then a free description with `#tags` anywhere in it. `#` lines are comments. The command is `hourline report | total | check | help | version`, with `--by` and `--then-by` (day, week, month, client, project, tag), `--format` (text, markdown, csv), `--this-week`, `--last-week`, `--this-month`, `--last-month`, `--from`, `--to`, `--project`, `--tag`, `--round` and `--round-up`. The README in the starter describes it all for the learner.

No dependencies, no `unsafe`, no network, no files written. 2,792 lines in the three crates' `src/` without their unit-test modules, of which about 1,800 are code (the rest doc comments and blank lines); about 960 more lines of unit tests, and the root package's tests.

## Layout

```
Cargo.toml                package `l11-<slug>` (the challenge id) AND [workspace]
src/lib.rs                the root package's library, `hourline_workspace`: a doc comment only
tests/cli.rs              the project's own end-to-end tests (not a stage file)
tests/<stage>.rs          the challenge's stage tests
samples/november.hours    a fortnight's timesheet the README and tests/cli.rs use
crates/hourline-core/     reads timesheets
crates/hourline-report/   groups, totals and renders them
crates/hourline-cli/      the `hourline` command (lib `hourline_cli` + bin `hourline`)
README.md  CONTRIBUTING.md  CHANGELOG.md
.github/workflows/ci.yml  jobs lint, test (three OSes), features, msrv
.gitignore                `/target` only
```

The root `Cargo.toml`:

- `[package] name = "l11-<slug>"`, `publish = false`, `[lib] name = "hourline_workspace"`. The package name must be the challenge id; the README calls the root package "the workspace root, holding the end-to-end tests" and never names it.
- `[dependencies]` on all three members by path and `version = "0.4.0"`, with `default-features = false` on `hourline-report` and `hourline-cli`, and `[features] default = ["csv"]`, `csv = ["hourline-report/csv", "hourline-cli/csv"]`. So `--no-default-features` at the root really does turn CSV off (Task 1 probe (b)): without `default-features = false` the members would keep their own defaults.
- `[workspace] members = [the three]`; no `default-members`, so plain `cargo test` runs only the root package. The README and CONTRIBUTING.md say `cargo test --workspace`.
- `[workspace.package]`: `version = "0.4.0"`, `edition = "2021"`, `rust-version = "1.74"`, `license = "MIT OR Apache-2.0"`, `repository = "https://git.example.org/hourline/hourline"`. Every package, root included, takes all of them with `.workspace = true`, so every crate has a `license` (cargo-deny needs one on each) and the MSRV lives in one place (Task 1 probe (c): clippy notices a change there, and not always one in a member's own `rust-version`).
- No `[workspace.lints]` or `[lints]` yet; Key in history adds them.

Each member's `[dependencies]` holds only the other hourline crates, by path and version. `hourline-report` has `[features] default = ["csv"], csv = []`; `hourline-cli` has `default = ["csv"], csv = ["hourline-report/csv"]` and depends on `hourline-report` with `default-features = false`.

What this layout means for checks (from Task 1's probes, and confirmed here):

- **Stage tests are the root package's `tests/<stage>.rs`.** Never a member's, and never a virtual workspace with `[[test]] path`.
- **`doctest` and `unit` checks see only the root package**, which has neither. To check a member's behaviour, call it from a root test file. The members' own doc tests and unit tests run under `cargo test --workspace`, which no check runs.
- **The `clippy` check** (`cargo clippy --all-targets -- -D warnings` at the root) lints the members' libraries and the `hourline` binary, and the root's tests, but not the members' unit tests. Lint those yourself with `cargo clippy --workspace --all-targets -- -D warnings`; the solution here is clean both ways, and with `--no-default-features`.
- **A root test that needs CSV** carries `#[cfg(feature = "csv")]`, as `tests/stretch1.rs`'s `weeks_in_csv_are_their_mondays` does, so the root's tests pass with `--no-default-features`.
- **A `regression` check's baseline** copies the whole starter, members included, and builds it separately: a second cold build, about a second.
- **The file list** shows `src/lib.rs` and `tests/` first, then `.github/workflows/ci.yml`, the root documents and `crates/...` alphabetically, and `samples/`. `.gitignore` arrives in the workspace but isn't listed.

## Public API, in brief

`hourline-core` (re-exported from its `lib.rs`):

- `Date` (`new`, `year`, `month`, `day`, `month_name`, `days_since_epoch`, `from_days_since_epoch`, `add_days`, `checked_add_days`, `days_until`, `weekday`, `week_start`, `month_start`, `month_end`, `long`; `FromStr` for `YYYY-MM-DD`, `Display`), `LongDate` ("Mon 2 Nov 2026"), `Weekday` (enum Monday..Sunday, `ALL`, `days_from_monday`, `name`, `short_name`, `FromStr`).
- `TimeOfDay` (`new`, `hour`, `minute`, `minutes_since_midnight`, `until`, `MIDNIGHT`), `Duration` (`ZERO`, `from_minutes`, `from_hours`, `minutes`, `hours_and_minutes`, `is_zero`, `round_up`, `round_nearest`, `decimal`; `Add`, `AddAssign`, `Sum`; `Display` "1h 05m"), `DecimalHours` ("1.08").
- `Project` (`new`, `client`, `name`, `client_or_name`, `matches`; ordered by client-or-name), `Tag` (`new`, `name`), `Logged` (enum `Span { start, end }` / `Amount(Duration)`), `Entry` (all fields public: `date`, `logged`, `project`, `description`, `tags`, `line`; `duration`, `span`, `has_tag`).
- `Timesheet` (`parse`, `from_entries`, `entries`, `len`, `is_empty`, `total`, `days`, `dates`, `projects`, `filter`, `extend`, `overlaps`), `Overlap<'a>` (`first`, `second`), `Filter` (public fields `from`, `to`, `project`, `tag`; `new`, `within`, `project`, `tag`, `range`, `matches`, `is_empty`), `DateRange` (`new`, `day`, `month_of`, `start`, `end`, `contains`, `days`, `dates`, `intersect`; `FromStr` `A..B`).
- `ErrorKind` (fourteen variants, each with a learner-readable `Display`), `ParseError` (`new`, `line`, `kind`; "line N: ...").

`hourline-report`: `ReportOptions` (all fields public: `grouping`, `then_by`, `rounding`, `filter`; `Default`), `Report` (public fields `grouping`, `then_by`, `groups`, `total`, `entries`, `range`, `rounding`; `build`, `group`, `is_empty`), `Group` (public `key`, `total`, `entries`, `subgroups`), `Grouping` (exhaustive enum Day, Week, Month, Client, Project (default), Tag; `ALL`, `name`, `keys`, `FromStr`), `GroupingError`, `GroupKey` (exhaustive enum; `code`, `Display`), `Rounding` (exhaustive enum Exact, Nearest(Duration), Up(Duration); `apply`), `Format` (Text, Markdown, `Csv` under the feature; `render`, `names`, `FromStr`), `FormatError` (Unknown, NotBuilt).

`hourline-cli`: `run(args, &mut Io) -> Result<(), CliError>`, `Io { stdin, stdout, today }` (so tests inject the date and never touch the clock or the terminal), `Command`, `ReportArgs`, `Period` (`bounds(today)`), `CliError` (Usage, Read, Parse, Write, Overlaps; `exit_code`), `USAGE`. `main.rs` only wires up the real stdin, stdout and clock.

Root tests drive the command with `hourline_cli::run` and a fixed `today`, reading timesheets from a string as `-` (stdin). No test writes a file or reads the clock.

## The project's world

- **Versions.** 0.1.0 (2026-05-04), 0.2.0 (2026-06-08), 0.3.0 (2026-07-27, the split into three crates and `--this-week`), 0.3.1 (2026-08-17), 0.4.0 (2026-10-05). Your first issue is at 0.4.0 with an empty `## [Unreleased]`. Issue #131 ("it worked last week", tag `v0.4.0`) is naturally later: forty-nine commits after 0.4.0 on the way to 0.5.0, the #121 fix among them.
- **Issue and pull request numbers.** Released changes cite #41 to #99. Your first issue's open issues are #104, #109, #113, #118 (with draft PR #124) and #121, and it mentions #97 (invoicing). The later challenges' titles take #131, #140, #152, #160, #171, #180 and #190; anything else a later challenge invents should stay clear of those and of #100 to #124. PR #140 closes issue #78 (opened 2026-07-14), so #78 is taken too. Issue #131's history cites #125 to #130, #132 to #139, #141 to #151 and #153 to #155 as the pull requests of its forty-nine commits, and older open issues #58, #61, #62, #67, #68, #73, #74, #76, #79, #82, #83, #84, #86, #87, #89, #91, #94, #96 and #98, so a challenge set after it should keep clear of those too.
- **People.** Maintainers `nashdown` and `tbirchwood`. Contributors seen so far: `ffenwick` (reported #121), `pmarlowe` (reported #78), `lstrand` (has #118), `gquayle`, `ovarga`, `hcarrow`. For commit authors, give them short invented full names (a long name folds the patch's `From:` line, which verify refuses) and `@example.org` addresses.
- **CONTRIBUTING.md** already has the rules later challenges enforce, so a later challenge should cite the rule rather than add one: choosing an issue (ready, claim it, `needs decision`, `epic`); fix where the mistake is; bring the callers along; a regression test through the public API named for the behaviour; a changelog bullet under Unreleased ending `(#NNN)`, released sections and version untouched; no new dependencies without an issue (PR #190); keep the public API compatible, deprecate before removing (Issue #160); CI's five commands, MSRV 1.74 in `[workspace.package]` (PR #171); commit subjects `area: Imperative summary (#NNN)` with area `core`, `report`, `cli`, `docs` or `ci`, within 72 characters and with no full stop, one change per commit, rebase not merge (PR #152); a description under *What changed*, *Why*, *How it was tested* and `Closes #NNN` (PR #140); never commit a secret, read it from the environment (Issue #180).
- **CI.** `.github/workflows/ci.yml` has `lint` (fmt, clippy `--workspace --all-targets`), `test` (Linux, macOS, Windows), `features` (`-p hourline-report --no-default-features`, `-p hourline-cli --no-default-features` build, `--all-features`) and `msrv` (`cargo +1.74 check --workspace --all-targets`). It uses only `actions/checkout@v4` and `rustup`, no third-party actions. PR #171 removes one job to have the learner add it back.

## Engine features later challenges will want

All documented in `docs/authoring.md`:

- **Histories** (*history/*): `[[history]]` and `[[solution_history]]` replay `git format-patch` patches into real commits when the workspace is made. For Issue #131, PR #152 and Issue #180. The tip of the checkout branch must be the starter byte for byte, stage test files aside; `tests/cli.rs` and `.gitignore` belong in the history. No commit may touch a stage test file, `Cargo.lock` or `target/`.
- **The `deny` check** (`{ kind = "deny" }`), for PR #190. It needs every crate in the graph to have a `license` (every hourline crate does, through `[workspace.package]`), reads `deny.toml` at the root, and never decides a stage alone.
- **`no_default_features = true` on a `test` check**, for PR #171's feature matrix. Because the root depends on the members with `default-features = false`, it turns CSV off all the way down.

## Gotchas found building it

- The planted bug must not show in the members' own tests, or `cargo test --workspace` gives it away. #121's survived because `date.rs` tests only properties that a Sunday-first week satisfies too, and `report.rs`'s weekly test counts groups without naming their Mondays. Do the same for anything you plant.
- Two of clippy's default lints were planted for Your first issue (`manual_strip` in `Tag`'s `FromStr`, `needless_range_loop` in `render/text.rs`) and are fixed in the canonical copy. Clippy stops at the first crate that fails, so planted lints in two crates arrive in two waves.
- Clippy respects `rust-version`: with 1.74 it doesn't suggest `is_none_or` for `map_or(true, ...)`, and the code uses `Option::map_or(true, ...)` in `filter.rs` and `project.rs` on purpose. Anything newer than 1.74 from the standard library fails the `incompatible_msrv` lint, which is how PR #171 can plant one.
- `Display` for `Duration`, `Project`, `Tag` and `GroupKey` goes through `Formatter::pad`, so widths work in tables. Keep that if you add one.
- The only `expect`s outside tests are in `Date::add_days`, `period.rs` and `main.rs`; there are no `unwrap`s outside tests. Issue #180's `[lints]` stage can deny `clippy::unwrap_used` without touching the library, given a `clippy.toml` that allows it in tests.
- A starter's `.gitignore` replaces the app's: keep `/target` in it.

## Natural homes for what later challenges plant

Suggestions, not decisions: each task makes its own and records it in the table.

- **Issue #131, bisecting.** Something users see in a report that a quiet refactor broke: `Duration`'s parsing (`decimal_form`, `clock_form`), `Rounding`, `Project`'s ordering, `Filter::matches` at its date ends, or CSV quoting. The breaking commit should also fix something else, so a revert fails other tests. The slower second regression could be `Timesheet::overlaps`.
- **PR #140, review.** A new feature in `hourline-report` or `hourline-core`, such as grouping by weekday or `Timesheet::entries_on(date)`. Cloning where a borrow would do and building a `Vec` where an iterator would do fit `Timesheet` and `Report` well.
- **PR #152, rebasing.** Two changes to one function, say `render/text.rs`'s `render` or `GroupKey`'s `Display`, with `main` renaming something the branch calls (`Duration::decimal`, `Date::long`).
- **Issue #160, callers.** `ReportOptions` is a struct of public fields, built with a full struct literal in `hourline-cli`'s `commands.rs` (`options`), so a new public field breaks a caller; a dedicated callers crate can stand in for outside users as well. `Grouping`, `GroupKey`, `Rounding` and `Format` are exhaustive enums. A badly named function to deprecate would have to be planted.
- **PR #171, red build.** Lint: anything in the crates. Feature matrix: code in `hourline-cli` or `hourline-report` that names `Format::Csv` outside `#[cfg(feature = "csv")]`. MSRV: a standard-library function newer than 1.74. The test that fails only in CI: a test depending on `HashMap` order (the project itself uses `BTreeMap` and `BTreeSet` everywhere) and on the current directory (`samples/` read by a relative path rather than through `CARGO_MANIFEST_DIR`).
- **Issue #180, a key.** `hourline-cli` sending a report to an invoicing service (#97 is the invoicing issue), with a key in a `config.rs` committed a year ago and later deleted. The key format must be invented and match no provider's pattern.
- **PR #190, a dependency.** A crate for `hourline-report`'s text tables or `hourline-cli`'s output colours, bringing eleven more, under `vendor/` with `[workspace] exclude = ["vendor"]`, each with a `license`.

## Who plants what, where

| Challenge | Point in the project's life | Planted | Where | Absent or fixed in the others |
|---|---|---|---|---|
| Your first issue (`l11-first-issue`, Task 4) | 0.4.0, Unreleased empty, no history | Bug #121: `Date::week_start` counts days since Sunday (`+ 4` from the Thursday epoch), so weeks run Sunday to Saturday; a workaround in `hourline-cli`'s `period.rs` (`week_of` adds a day) that the fix breaks; clippy `manual_strip` and `needless_range_loop`. `ISSUES.md` with #104, #109, #113, #118, #121. | `crates/hourline-core/src/date.rs`, `crates/hourline-cli/src/period.rs`, `crates/hourline-core/src/entry.rs`, `crates/hourline-report/src/render/text.rs` | All fixed in the canonical copy (`week_start` builds on `weekday`, `week_of` uses it as it is). A challenge set after #121 lists its fix in the changelog; one set before 0.4.0 has neither the bug's fix nor `--then-by`. |
| Issue #131: it worked last week (`l11-worked-last-week`, Task 5) | History: patch 0001 imports 0.4.0 (Your first issue's starter, `ISSUE.md` in place of `ISSUES.md`), tagged `v0.4.0`; patches 0002–0050 are forty-nine commits to 2026-12-16, the #121 fix (0009), the two clippy fixes (0003, 0004) and Unreleased bullets for #67, #79, #86, #62, #61, #91, #74, #94, #68, #121, #146, #83, #89, #128, #130, #133, #135, #139 among them. Tip `ba0d95ae701bd87ba9a48e848b77f41ccc5af839`, named in `tests/core.rs` and, as `ba0d95a`, in the brief as stretch 3's bad end. | Regression 1, patch 0016 `core: Read project names in any case (#86)`, 2026-11-02: `Project` becomes one lower-case `text` plus the `/`'s position, so names may have capitals (kept, and pinned by stretch2), and `matches` checks a client pattern with `starts_with`, so `--project acme` takes in `acme-labs/...` and `int` matches `internal`. The issue says the reporter built `main` on 12 November, so its suspects are the commits before then. The decoys among them, each with a bullet, are 0008 (#67, `--project` or `--tag` twice refused), 0014 (#79, `Project::check_pattern`), 0018 (#62, 11-04, a client's projects sort before a client-less project of the same name), 0020 (#68, 11-06, `Filter::left_out_by`, with `Filter::matches` rewritten on it, 87 lines of `filter.rs`) and 0022 (#91, 11-10, `--project acme/` is `acme`, in `check_pattern` and `matches`). Regression 2, patch 0039 `cli: Name the line that isn't UTF-8 in a timesheet (#146)`: `commands.rs`'s `load` reads input one byte per `read` call. It was reported on 17 December, after the tip, so every commit is a suspect. Its decoys are 0028 (#74, `-` twice refused), 0042 (#83, a timesheet named twice read once), 0044 (#89, a folder named as a timesheet) and 0047 (#94, `read_text` sized from the file's length). Patches 0036 (#143, `render/text/widths.rs` left out) and 0037 (#144, `digits` renamed to `read_digits` but not in `time.rs`) don't build; 0038 (#145) mends both. New public items since 0.4.0: `Date::is_weekend`, `Weekday::is_weekend`, `Duration::from_hours_and_minutes`, `Timesheet::tags`, `Project::check_pattern`, `Filter::left_out_by` and `LeftOut`; `--dates`, plural `--by` names, `--round` with `--round-up` refused, `--project` and `--tag` once each, `-` once, `--project acme/`, timesheets named twice counted once. | `crates/hourline-core/src/{project,filter}.rs`, `crates/hourline-cli/src/{args,commands}.rs`, `crates/hourline-report/src/render/text.rs` (and `text/widths.rs`), `crates/hourline-core/src/{parse,date,duration,time}.rs` | Only here. `matches` compares `client_or_name()` in the solution. The byte-at-a-time reading is left in the solution (stretch 3 only asks which commit). The other challenges have neither change, nor the case-folding, nor the decoys. |
| PR #140: changes requested (`l11-changes-requested`, Task 6) | 0.4.0 with #121 fixed (the canonical copy), no history, plus the learner's pull request #140 applied: `hourline gaps [--at-least <duration>]` for issue #78 ("What did I forget to log?", opened by `pmarlowe`, `help wanted`), the time between clock-span entries on each day. New public items: `hourline_core::Gap` (fields `date`, `start`, `end`, `before`, `after`; `duration`) and `Timesheet::gaps`, `hourline_cli::GapsArgs` and `Command::Gaps`; USAGE, README (a `gaps` paragraph with the sample's `--at-least 30m` output) and an `### Added` bullet ending `(#78)` under Unreleased; the PR's own `tests/gaps.rs` (four one-day tests through `hourline_cli::run`) and unit tests `finds_the_time_between_entries` and `an_entry_inside_a_longer_one_leaves_no_gap` in `sheet.rs`. `REVIEW.md` holds the issue, `tbirchwood`'s "changes requested" summary (no description) and eight comments in file order (the spec says six; two sound ones were added so that stretch 2 has three open candidates). Planted: comment 1, `--at-least` maps its error to `CliError::Parse` with `ParseError::new(0, ..)` (exit 1, "line 0"), not `Usage`; comment 2 (right, open until stretch 2), the unknown-option message should add "which takes only `--at-least`"; comment 3 (right, open), `LongDate`'s `Display` ignores widths, so `commands.rs` calls `to_string()`: make it `f.pad`; comment 4, `Gap` clones its two entries (should borrow, like `Overlap`); comment 5, `gaps` returns `Vec<Gap>` (should be `impl Iterator<Item = Gap<'_>>`); comment 6, `spans[0]` panics with no clock times; comment 8, no two-day test, and the loop never compares dates, so one day's latest entry carries into the next; comment 7 is the wrong one: it suggests dropping `if end > covered` ("sorted by start"), which breaks the documented nested case. Stretch 3's tests check comments 2 and 3 were applied. | `crates/hourline-core/src/{sheet,lib}.rs`, `crates/hourline-cli/src/{args,commands,lib}.rs`, `crates/hourline-core/src/date.rs` (solution only: `LongDate` pads), `tests/gaps.rs`, `README.md`, `CHANGELOG.md`, `REVIEW.md` | Only here: no other challenge has `gaps`, `Gap` or `GapsArgs`, and issue #78 is used only here. The solution keeps `gaps` lazy (`filter_map` over the sorted spans with a `move` closure) and adds `Copy` to `Gap`; `LongDate`'s `Display` goes through `f.pad` in the solution only, so a later challenge starting from the canonical copy still has the unpadded one. |
