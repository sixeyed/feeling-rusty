//! `rusty verify`: check that every challenge is well-formed and that its solution really works.

use crate::checks::{self, CheckEnv, Outcome};
use crate::content::{Challenge, CheckSpec, Content, Kind, Stage};
use crate::workspace::{self, copy_tree};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub struct Options {
    pub only: Option<String>,
    pub static_only: bool,
    pub strict: bool,
}

fn static_problems(c: &Challenge) -> Vec<String> {
    let mut problems = Vec::new();
    let expected_prefix = format!("l{}-", c.level);
    if !c.id.starts_with(&expected_prefix) {
        problems.push(format!("id should start with {expected_prefix}"));
    }
    if c.summary.trim().is_empty() {
        problems.push("summary is empty".into());
    }
    if c.intro.trim().is_empty() {
        problems.push("brief.md has no intro above the first stage marker".into());
    }
    if !c.starter_dir().join("Cargo.toml").exists() {
        problems.push("starter/Cargo.toml is missing".into());
    }
    if !c.solution_dir().exists() {
        problems.push("solution/ is missing".into());
    }
    if let Some(p) = learner_adds_kind_problem(c.kind, &c.learner_adds) {
        problems.push(p);
    }
    if c.kind != Kind::Capstone && c.stages.len() != 4 {
        problems.push(format!(
            "expected 4 stages (core + 3 stretches), found {}",
            c.stages.len()
        ));
    }
    for s in &c.stages {
        if s.brief.trim().is_empty() {
            problems.push(format!("{}: no brief", s.id));
        }
        if s.hints.len() != 3 {
            problems.push(format!(
                "{}: expected 3 hints, found {}",
                s.id,
                s.hints.len()
            ));
        }
        if s.walkthrough.trim().is_empty() {
            problems.push(format!("{}: no walkthrough", s.id));
        }
        problems.extend(test_target_problems(s, &c.solution_dir().join("tests")));
        problems.extend(skippable_only_problem(s));
        // A source check that the starter already passes would teach nothing.
        for check in &s.checks {
            if let CheckSpec::Source {
                file,
                needs,
                forbids,
                message,
            } = check
                && checks::run_source(&c.starter_dir(), file, needs, forbids, message).status
                    == Outcome::Passed
            {
                problems.push(format!(
                    "{}: the source check \"{message}\" already passes on the starter",
                    s.id
                ));
            }
        }
    }
    problems.extend(test_target_name_problems(&c.stages));
    problems.extend(folded_from_problems(c));
    if let Ok(text) = std::fs::read_to_string(c.dir.join("challenge.toml")) {
        problems.extend(test_key_problems(&text));
    }
    problems
}

/// A patch whose `From:` line is folded over several lines, as `git format-patch` folds a long
/// name: git reads some of those with the email as the author's name, so the commit isn't the one
/// the patch came from, and other versions of git may read it otherwise.
fn folded_from_problems(c: &Challenge) -> Vec<String> {
    let mut problems = Vec::new();
    for history in [&c.history, &c.solution_history].into_iter().flatten() {
        match crate::history::folded_from_lines(history) {
            Ok(folded) => problems.extend(folded.iter().map(|p| {
                format!(
                    "{}: its From line is folded over several lines, which git doesn't read the same way every time: give the author a shorter name, so git format-patch writes it on one line",
                    p.strip_prefix(&c.dir).unwrap_or(p).display()
                )
            })),
            Err(e) => problems.push(format!("could not read the history's patches: {e:#}")),
        }
    }
    problems
}

/// The tool a skippable check needs, by its kind.
fn tool_of(kind: &str) -> &'static str {
    if kind == "deny" { "cargo-deny" } else { "Miri" }
}

/// The kinds of a stage's skippable checks, each once: `miri` before `deny`, the older first.
fn skippable_kinds(stage: &Stage) -> Vec<&'static str> {
    ["miri", "deny"]
        .into_iter()
        .filter(|kind| stage.checks.iter().any(|c| c.kind() == *kind))
        .collect()
}

/// A `miri` or `deny` check is skipped wherever its tool isn't installed, and a skipped check
/// can't pass a stage, so a stage needs a check of another kind to be passable without it.
fn skippable_only_problem(s: &Stage) -> Option<String> {
    s.checks.iter().all(CheckSpec::is_skippable).then(|| {
        let kinds = skippable_kinds(s);
        let tools: Vec<&str> = kinds.iter().map(|k| tool_of(k)).collect();
        format!(
            "{}: every check is a {} check, which is skipped where {} isn't installed: add a check of another kind, such as {{ kind = \"test\" }}, so the stage can pass without it",
            s.id,
            kinds.join(" or "),
            tools.join(" or ")
        )
    })
}

/// Every file a stage's `test` and `miri` checks run must have at least one test: in the starter, or, for a
/// file the learner writes, in the solution (`solution_tests` is its `tests/` directory).
fn test_target_problems(s: &Stage, solution_tests: &Path) -> Vec<String> {
    let targets: BTreeSet<&str> = s.test_targets().collect();
    let mut problems = Vec::new();
    for t in targets {
        if let Some(names) = s.test_names.get(t) {
            if names.is_empty() {
                problems.push(format!("{}: starter/tests/{t}.rs has no tests", s.id));
            }
            continue;
        }
        if t == s.id {
            problems.push(format!(
                "{}: starter/tests/{t}.rs is missing: a stage's own tests go in the starter, and only a file named by target can be one the learner writes",
                s.id
            ));
            continue;
        }
        match std::fs::read_to_string(solution_tests.join(format!("{t}.rs"))) {
            Err(_) => problems.push(format!(
                "{}: tests/{t}.rs is in neither starter/tests nor solution/tests: put it in the starter, or in the solution if the learner writes it",
                s.id
            )),
            Ok(source) if crate::content::test_names_in(&source).is_empty() => problems.push(
                format!(
                    "{}: solution/tests/{t}.rs, which the learner writes, has no tests",
                    s.id
                ),
            ),
            Ok(_) => {}
        }
    }
    problems
}

/// A `test` or `miri` check's `target` names a file directly in `tests/`, without `.rs`, and not
/// a stage's own `tests/<stage id>.rs`: that file belongs to its stage, which runs it without a
/// target.
fn test_target_name_problems(stages: &[Stage]) -> Vec<String> {
    let mut problems = Vec::new();
    for s in stages {
        for check in &s.checks {
            let (CheckSpec::Test {
                target: Some(t), ..
            }
            | CheckSpec::Miri {
                target: Some(t), ..
            }) = check
            else {
                continue;
            };
            if t.is_empty()
                || t.chars().all(|c| c == '.')
                || t.contains(['/', '\\'])
                || Path::new(t)
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("rs"))
            {
                problems.push(format!(
                    "{}: the test target \"{t}\" must be a file name in tests/ without .rs, such as stretch2_serde",
                    s.id
                ));
            } else if stages.iter().any(|other| other.id == *t) {
                problems.push(format!(
                    "{}: the test target \"{t}\" is a stage's id, so its file is that stage's tests: leave target out to run this stage's own tests, or name another file",
                    s.id
                ));
            }
        }
    }
    problems
}

/// Every kind of check and the keys it takes besides `kind`, in the order the docs list them.
const CHECK_KEYS: [(&str, &[&str]); 10] = [
    ("test", &["target", "features", "no_default_features"]),
    ("clippy", &[]),
    ("fmt", &[]),
    ("doctest", &[]),
    ("unit", &[]),
    ("regression", &["test"]),
    ("answer", &["file", "expect"]),
    ("source", &["file", "needs", "forbids", "message"]),
    (
        "miri",
        &["target", "features", "no_default_features", "starter_fails"],
    ),
    ("deny", &["checks"]),
];

/// "a" or "an", for a kind of check: of the kinds, only `answer` takes "an".
fn a(kind: &str) -> &'static str {
    if kind == "answer" { "an" } else { "a" }
}

/// "a, b and c".
fn and_list(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Every key on a check must be one its kind takes. Loading ignores the keys a check doesn't
/// have, so a misspelt one, or one that belongs to another kind, would do nothing:
/// `challenge_toml` is the file's text.
fn test_key_problems(challenge_toml: &str) -> Vec<String> {
    let Ok(doc) = challenge_toml.parse::<toml::Table>() else {
        // Unreachable in practice: a challenge is only loaded once this same file has parsed.
        return Vec::new();
    };
    let mut problems = Vec::new();
    let stages = doc.get("stage").and_then(toml::Value::as_array);
    for stage in stages.into_iter().flatten() {
        let id = stage.get("id").and_then(toml::Value::as_str).unwrap_or("?");
        let checks = stage.get("checks").and_then(toml::Value::as_array);
        for check in checks
            .into_iter()
            .flatten()
            .filter_map(toml::Value::as_table)
        {
            let kind = check
                .get("kind")
                .and_then(toml::Value::as_str)
                .unwrap_or("?");
            // An unknown kind stops the challenge loading.
            let Some((_, takes)) = CHECK_KEYS.iter().find(|(k, _)| *k == kind) else {
                continue;
            };
            for key in check
                .keys()
                .filter(|k| *k != "kind" && !takes.contains(&k.as_str()))
            {
                let others: Vec<&str> = CHECK_KEYS
                    .iter()
                    .filter(|(_, keys)| keys.contains(&key.as_str()))
                    .map(|(k, _)| *k)
                    .collect();
                problems.push(match others.as_slice() {
                    [] if takes.is_empty() => format!(
                        "{id}: {} {kind} check has no key {key}: it takes none besides kind",
                        a(kind)
                    ),
                    [] => format!(
                        "{id}: {} {kind} check has no key {key}: it takes {}",
                        a(kind),
                        and_list(takes)
                    ),
                    [first, ..] => format!(
                        "{id}: {} {kind} check can't take {key}: only {} {} check can",
                        a(kind),
                        a(first),
                        others.join(" or ")
                    ),
                });
            }
        }
    }
    problems
}

/// What the cargo runs found: the problems, and how many checks of each skippable kind (`miri`,
/// `deny`) were skipped because their tool isn't installed.
#[derive(Default)]
struct Dynamic {
    problems: Vec<String>,
    skipped: BTreeMap<&'static str, usize>,
}

/// Count each check that was skipped, by its kind.
fn count_skipped(skipped: &mut BTreeMap<&'static str, usize>, items: &[checks::CheckItem]) {
    for item in items.iter().filter(|i| i.status == Outcome::Skipped) {
        *skipped.entry(item.kind).or_default() += 1;
    }
}

async fn dynamic_problems(c: &Challenge, env: &CheckEnv) -> Dynamic {
    let mut problems = Vec::new();
    let mut skipped = BTreeMap::new();
    let Some(core) = c.stages.first() else {
        return Dynamic::default();
    };
    let work = match tempfile::tempdir() {
        Ok(d) => d,
        Err(e) => return failed(format!("could not create a temp dir: {e}")),
    };
    let dir = work.path().join(&c.id);
    let starter = c.starter_dir();

    // 1. The starter, with only the core tests, must not already pass, with its miri and deny
    // checks left out: they're skipped where their tools aren't installed, so they can't be what
    // fails. It's made as the runner makes a learner's workspace, its git repository included.
    let repository = starter_repository_problems(c, &dir);
    if !dir.join("Cargo.toml").exists() {
        return Dynamic {
            problems: repository,
            skipped,
        };
    }
    problems.extend(repository);
    let kinds = skippable_kinds(core);
    let core = &without_skippable(core);
    let r = checks::run_stage(c, core, &dir, &starter, env).await;
    if r.status == Outcome::Passed {
        problems.push(if kinds.is_empty() {
            "the starter already passes the core stage".into()
        } else {
            format!(
                "the starter already passes the core stage's checks other than {}. {}",
                kinds.join(" and "),
                needs_an_ordinary_check(&kinds)
            )
        });
    }
    let build_output: Vec<&str> = r
        .items
        .iter()
        .filter(|i| i.status == Outcome::BuildError)
        .map(|i| i.output.as_str())
        .collect();
    let core_problem =
        starter_core_problem(c.kind, r.status, &build_output.join("\n"), &c.learner_adds);
    if core_problem.is_none() && r.status == Outcome::BuildError {
        problems.extend(core_with_crates_added(c, core, &dir, &starter, env).await);
    }
    problems.extend(core_problem);

    // 1b. Every later stage with a miri or deny check must also fail on the starter without
    // them, each miri check with starter_fails must find undefined behaviour there, and each deny
    // check must fail there.
    // What it skips isn't counted: step 2 runs every check, and counts each that's skipped.
    let on_starter =
        skippable_on_starter(c, &work.path().join(format!("{}-starter", c.id)), env).await;
    problems.extend(on_starter);

    // 2. With the solution laid over the full starter, every stage must pass.
    let _ = std::fs::remove_dir_all(&dir);
    match solution_workspace(c, &dir) {
        Ok(found) => problems.extend(found),
        Err(e) => {
            problems.push(format!("could not overlay the solution: {e:#}"));
            return Dynamic { problems, skipped };
        }
    }
    for stage in &c.stages {
        let r = checks::run_stage(c, stage, &dir, &starter, env).await;
        count_skipped(&mut skipped, &r.items);
        if r.status != Outcome::Passed {
            let unpassed = r
                .items
                .iter()
                .filter(|i| !matches!(i.status, Outcome::Passed | Outcome::Skipped));
            for item in unpassed {
                let failed: Vec<&str> = item
                    .tests
                    .iter()
                    .filter(|t| t.status == "failed")
                    .map(|t| t.name.as_str())
                    .collect();
                let first_lines: Vec<&str> = item.output.lines().take(8).collect();
                problems.push(format!(
                    "solution fails {} / {}: {:?} {}\n{}",
                    stage.id,
                    item.title,
                    item.status,
                    failed.join(", "),
                    first_lines.join("\n")
                ));
            }
        }
    }

    // 3. The solution is the example the learner will read: lint- and format-clean.
    problems.extend(solution_lint_problems(&dir, env).await);
    Dynamic { problems, skipped }
}

/// Clippy and rustfmt on the solution, laid over the starter in `dir`.
async fn solution_lint_problems(dir: &Path, env: &CheckEnv) -> Vec<String> {
    let mut problems = Vec::new();
    for (label, args) in [
        (
            "clippy",
            vec!["clippy", "--all-targets", "--", "-D", "warnings"],
        ),
        ("rustfmt", vec!["fmt", "--check"]),
    ] {
        let mut cargo = tokio::process::Command::new("cargo");
        for key in crate::history::git_variables() {
            cargo.env_remove(key);
        }
        let out = cargo
            .args(&args)
            .current_dir(dir)
            .env("CARGO_TARGET_DIR", &env.target_dir)
            .env("CARGO_TERM_COLOR", "never")
            .output()
            .await;
        match out {
            Ok(o) if o.status.success() => {}
            Ok(o) => {
                let text = format!(
                    "{}{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                );
                let first: Vec<&str> = text
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .take(10)
                    .collect();
                problems.push(format!(
                    "solution is not {label}-clean:\n{}",
                    first.join("\n")
                ));
            }
            Err(e) => problems.push(format!("could not run cargo {label}: {e}")),
        }
    }
    problems
}

/// Why a stage with skippable checks of these kinds needs another check that its starter fails.
fn needs_an_ordinary_check(kinds: &[&str]) -> String {
    let tools: Vec<&str> = kinds.iter().map(|k| tool_of(k)).collect();
    let tools = tools.join(" or ");
    format!(
        "A stage needs an ordinary check its starter fails: a {} check is skipped where {tools} isn't installed, so a stage only {tools} fails on the starter could be passed without changing anything.",
        kinds.join(" or ")
    )
}

/// The stage with its `miri` and `deny` checks left out.
fn without_skippable(stage: &Stage) -> Stage {
    Stage {
        checks: stage
            .checks
            .iter()
            .filter(|c| !c.is_skippable())
            .cloned()
            .collect(),
        ..stage.clone()
    }
}

/// Does the starter fail one of the stage's ordinary checks on its own account: its own status
/// `Failed`, not a build error (a declared module, say, would make it build and maybe pass) and
/// not a check that only waits on one that didn't build?
fn fails_an_ordinary_check(items: &[checks::CheckItem]) -> bool {
    items
        .iter()
        .any(|i| i.status == Outcome::Failed && !i.waiting)
}

/// Did a `miri` check fail because Miri found something, rather than for a failed assertion, an
/// operation Miri doesn't support or the time limit? Miri reports undefined behaviour (data races
/// and Stacked or Tree Borrows violations included) as "Undefined Behavior", and a leak as
/// "memory leaked", and a deadlock as "a thread deadlocked". An abort ("abnormal termination")
/// isn't counted: an ordinary run aborts too, so it isn't something only Miri finds.
fn miri_found_something(output: &str) -> bool {
    output.contains("Undefined Behavior")
        || output.contains("memory leaked")
        // A deadlock Miri sees at once, where an ordinary run would only hang until the limit.
        || output.contains("error: a thread deadlocked")
}

/// On the starter, with all its test files in `dir`: every stage after the core that has a `miri`
/// or `deny` check must fail its other checks (the core is checked that way in step 1), each
/// `miri` check with `starter_fails` must find undefined behaviour wherever Miri is installed,
/// and each `deny` check must fail wherever cargo-deny is. Those run alone, not after the stage's
/// other checks, so they run even where the starter's tests fail.
async fn skippable_on_starter(c: &Challenge, dir: &Path, env: &CheckEnv) -> Vec<String> {
    let mut problems = Vec::new();
    for (i, stage) in c.stages.iter().enumerate() {
        let starter_fails = stage.checks.iter().any(|c| {
            matches!(
                c,
                CheckSpec::Miri {
                    starter_fails: true,
                    ..
                }
            )
        });
        let kinds = skippable_kinds(stage);
        let has_deny = kinds.contains(&"deny");
        if kinds.is_empty() || (i == 0 && !starter_fails && !has_deny) {
            continue;
        }
        if !dir.exists()
            && let Err(e) = workspace_with_every_stage(c, dir)
        {
            return vec![format!("could not copy the starter: {e:#}")];
        }
        // The core's passing starter is reported by step 1, so the core's other checks only
        // need running again for starter_fails.
        if i > 0 || starter_fails {
            let r =
                checks::run_stage(c, &without_skippable(stage), dir, &c.starter_dir(), env).await;
            if r.status == Outcome::Passed && i > 0 {
                problems.push(format!(
                    "{}: the starter already passes this stage's checks other than {}. {}",
                    stage.id,
                    kinds.join(" and "),
                    needs_an_ordinary_check(&kinds)
                ));
            } else if r.status != Outcome::Passed
                && starter_fails
                && !fails_an_ordinary_check(&r.items)
            {
                problems.push(format!(
                    "{}: the starter has a bug only Miri finds (starter_fails), but none of the stage's other checks fails on it: they don't build, or are waiting on ones that don't. A stage whose starter has a bug only Miri finds needs an ordinary check, such as a source check or a lint, that the starter fails, so the stage can't be passed unchanged without Miri.",
                    stage.id
                ));
            }
        }
        for check in &stage.checks {
            let alone = Stage {
                checks: vec![check.clone()],
                ..stage.clone()
            };
            match check {
                CheckSpec::Miri {
                    starter_fails: true,
                    ..
                } => {}
                CheckSpec::Deny { .. } => {
                    let r = checks::run_stage(c, &alone, dir, &c.starter_dir(), env).await;
                    let item = &r.items[0];
                    if item.status == Outcome::Passed {
                        problems.push(format!(
                            "{}: the deny check \"{}\" already passes on the starter, so it shows nothing: give the starter a dependency the stage's policy rejects, or no deny.toml yet. Either way the learner writes deny.toml, and cargo deny passes on any policy it accepts, so pin the policy itself too, with a source check on deny.toml or a test",
                            stage.id, item.title
                        ));
                    }
                    continue;
                }
                _ => continue,
            }
            let r = checks::run_stage(c, &alone, dir, &c.starter_dir(), env).await;
            let item = &r.items[0];
            match item.status {
                Outcome::Failed if miri_found_something(&item.output) => {}
                Outcome::Skipped => {}
                status => {
                    let problem = format!(
                        "{}: {} has starter_fails, so Miri should find undefined behaviour in the starter, but it is {status:?} with no \"Undefined Behavior\", \"memory leaked\" or \"a thread deadlocked\" from Miri\n{}",
                        stage.id,
                        item.title,
                        item.output.lines().take(8).collect::<Vec<_>>().join("\n")
                    );
                    problems.push(problem.trim_end().to_string());
                }
            }
        }
    }
    problems
}

fn failed(problem: String) -> Dynamic {
    Dynamic {
        problems: vec![problem],
        skipped: BTreeMap::new(),
    }
}

/// "1 miri check", "3 deny checks".
fn check_count(kind: &str, n: usize) -> String {
    if n == 1 {
        format!("1 {kind} check")
    } else {
        format!("{n} {kind} checks")
    }
}

/// The line after the run when some checks of this kind didn't run: for `miri`, the nightly or
/// its components aren't installed, or Miri couldn't build its standard library; for `deny`,
/// cargo-deny isn't installed.
fn skipped_summary(kind: &str, n: usize, toolchain: &str) -> String {
    let were = if n == 1 { "was" } else { "were" };
    let count = check_count(kind, n);
    if kind == "deny" {
        format!(
            "cargo-deny isn't installed here, so {count} {were} skipped. Install it with: cargo install --locked cargo-deny@{}",
            checks::pinned_cargo_deny()
        )
    } else {
        format!(
            "Miri didn't run here, so {count} {were} skipped. If the nightly isn't installed, install it with: rustup toolchain install {toolchain} --profile minimal --component miri,rust-src. If it is, build Miri's standard library once while online with: cargo +{toolchain} miri setup"
        )
    }
}

/// The line under a challenge's `ok` when some of its checks of this kind didn't run.
fn skipped_note(kind: &str, n: usize) -> String {
    let why = if kind == "deny" {
        "cargo-deny isn't installed here"
    } else {
        "Miri didn't run here"
    };
    format!("({} skipped: {why})", check_count(kind, n))
}

/// `learner_adds` only means something for the kinds whose starter must compile: for any other
/// kind verify would ignore it, so a challenge that sets it is told so.
fn learner_adds_kind_problem(kind: Kind, learner_adds: &[String]) -> Option<String> {
    (!learner_adds.is_empty() && !matches!(kind, Kind::Write | Kind::FixBug | Kind::Issue)).then(
        || {
            format!(
                "learner_adds is only for write, fix-bug and issue challenges, and this one is {kind:?}"
            )
        },
    )
}

/// What's wrong, if anything, with how the starter's core stage came out for its kind:
/// `status` is the stage's outcome, `build_output` the compiler's output if it didn't build.
fn starter_core_problem(
    kind: Kind,
    status: Outcome,
    build_output: &str,
    learner_adds: &[String],
) -> Option<String> {
    match (kind, status) {
        (Kind::FixCompile, Outcome::Failed) => {
            Some("kind is fix-compile but the starter compiles".into())
        }
        // The learner's first job is to add a crate: the core tests can't build without it,
        // and nothing else may stop them building.
        (Kind::Write | Kind::FixBug | Kind::Issue, Outcome::BuildError)
            if !learner_adds.is_empty() =>
        {
            only_missing_crates(build_output, learner_adds)
                .err()
                .map(|e| {
                    format!(
                        "kind is {kind:?} and the starter's core tests may only fail to build for want of {}, but {e}",
                        learner_adds.join(", ")
                    )
                })
        }
        (Kind::Write | Kind::FixBug | Kind::Issue, Outcome::BuildError) => Some(format!(
            "kind is {kind:?} but the starter doesn't compile with the core tests"
        )),
        (_, Outcome::Failed | Outcome::Passed) if !learner_adds.is_empty() => Some(format!(
            "learner_adds lists {}, but the starter's core tests build without it",
            learner_adds.join(", ")
        )),
        _ => None,
    }
}

/// rustc's wording is all this reads, and the test fixtures below are rustc 1.100's output:
/// re-capture them when the toolchain is bumped, or a reworded label fails Rota in verify
/// while these tests still pass.
///
/// The crate a compiler error says is missing, if it is that kind of error: rustc names it
/// as an "unresolved module or unlinked crate" for `use chrono::...` and `chrono::...`, as
/// not "in the list of imported crates" for `::chrono::...`, and as "no external crate" for
/// `use chrono;`.
fn missing_crate_named(line: &str) -> Option<&str> {
    [
        ("unresolved module or unlinked crate `", "`"),
        ("no external crate `", "`"),
        ("could not find `", "` in the list of imported crates"),
    ]
    .into_iter()
    .find_map(|(before, after)| {
        let rest = &line[line.find(before)? + before.len()..];
        Some(&rest[..rest.find(after)?])
    })
}

/// When the starter's library is what needs the crates, cargo stops before it reaches the core
/// tests, so they haven't been compiled at all. This adds the crates the way the learner will,
/// with the solution's `Cargo.toml`, and runs the core stage on the starter again. Only for a
/// starter that lists `learner_adds` and whose kind must compile.
async fn core_with_crates_added(
    c: &Challenge,
    core: &Stage,
    dir: &Path,
    starter: &Path,
    env: &CheckEnv,
) -> Option<String> {
    if c.learner_adds.is_empty() || !matches!(c.kind, Kind::Write | Kind::FixBug | Kind::Issue) {
        return None;
    }
    let manifest = c.solution_dir().join("Cargo.toml");
    let added = if manifest.exists() {
        if let Err(e) = std::fs::copy(&manifest, dir.join("Cargo.toml")) {
            return Some(format!("could not copy the solution's Cargo.toml: {e}"));
        }
        let r = checks::run_stage(c, core, dir, starter, env).await;
        let output: Vec<&str> = r.items.iter().map(|i| i.output.as_str()).collect();
        Some((r.status, output.join("\n")))
    } else {
        None
    };
    crates_added_problem(added, &c.learner_adds)
}

/// What's wrong, if anything, with the starter's core stage once the crates in `learner_adds`
/// are added: `added` is its outcome and output with the solution's `Cargo.toml`, or `None` if
/// the solution has no `Cargo.toml` to add them with. The core tests must build and fail.
fn crates_added_problem(
    added: Option<(Outcome, String)>,
    learner_adds: &[String],
) -> Option<String> {
    let crates = learner_adds.join(", ");
    match added {
        None => Some(format!(
            "learner_adds lists {crates}, but the solution has no Cargo.toml that adds them"
        )),
        Some((Outcome::Failed, _)) => None,
        Some((Outcome::BuildError, output)) => {
            let first: Vec<&str> = output
                .lines()
                .filter(|l| !l.trim().is_empty())
                .take(8)
                .collect();
            Some(format!(
                "with {crates} added (the solution's Cargo.toml), the starter's core tests still don't build:\n{}",
                first.join("\n")
            ))
        }
        Some((status, _)) => Some(format!(
            "with {crates} added (the solution's Cargo.toml), the starter's core stage should fail, but it is {status:?}"
        )),
    }
}

/// The paths a diagnostic's first line names in backticks, such as `chrono` and
/// `crate::nope` in "unresolved imports `chrono`, `crate::nope`".
fn named_in(header: &str) -> Vec<&str> {
    let message = header.split_once("]: ").map_or(header, |(_, m)| m);
    message.split('`').skip(1).step_by(2).collect()
}

/// Checks that a failed build's output (cargo's stderr) has only unresolved imports or paths
/// (E0432, E0433) naming crates in `learner_adds`, and at least one of them. On failure, says
/// which errors don't fit.
fn only_missing_crates(output: &str, learner_adds: &[String]) -> Result<(), String> {
    // Split into diagnostics: each starts at a line beginning `error` or `warning`.
    let mut errors: Vec<Vec<&str>> = Vec::new();
    let mut in_error = false;
    for line in output.lines() {
        if line.starts_with("error") {
            let summary = line.starts_with("error: could not compile")
                || line.starts_with("error: aborting due to");
            in_error = !summary;
            if in_error {
                errors.push(vec![line]);
            }
        } else if line.starts_with("warning") {
            in_error = false;
        } else if in_error && let Some(lines) = errors.last_mut() {
            lines.push(line);
        }
    }

    // Cargo's package names may have hyphens; rustc's crate names have underscores.
    let listed: Vec<String> = learner_adds.iter().map(|c| c.replace('-', "_")).collect();
    let is_listed = |name: &str| listed.iter().any(|c| c == name);
    let mut explained = 0;
    let mut others = Vec::new();
    for lines in &errors {
        let header = lines[0];
        let unresolved = header.starts_with("error[E0432]") || header.starts_with("error[E0433]");
        let missing: Vec<&str> = lines
            .iter()
            .filter_map(|l| missing_crate_named(l))
            .collect();
        // One diagnostic can cover several paths of a `use` tree, and its header names them
        // all: every one must be a listed crate, not only the first label that names a crate.
        let named = named_in(header);
        if unresolved && !missing.is_empty() && named.iter().all(|n| is_listed(n)) {
            explained += 1;
            continue;
        }
        if !unresolved || named.is_empty() {
            others.push(format!("`{header}`"));
            continue;
        }
        for name in named.into_iter().filter(|n| !is_listed(n)) {
            if missing.contains(&name) {
                others.push(format!(
                    "`{name}` is missing too, and learner_adds doesn't list it"
                ));
            } else {
                others.push(format!("`{header}`"));
                break;
            }
        }
    }
    if !others.is_empty() {
        Err(format!("the build also fails with: {}", others.join("; ")))
    } else if explained == 0 {
        Err("no compiler error names a missing crate".into())
    } else {
        Ok(())
    }
}

/// Everything wrong with one challenge: the cargo runs only once the structure is sound.
async fn challenge_problems(
    content: &Content,
    c: &Challenge,
    env: &CheckEnv,
    static_only: bool,
) -> Dynamic {
    let mut problems = static_problems(c);
    for p in &c.prerequisites {
        if content.get(p).is_none() {
            problems.push(format!("unknown prerequisite {p}"));
        }
    }
    if !problems.is_empty() || static_only {
        return Dynamic {
            problems,
            skipped: BTreeMap::new(),
        };
    }
    dynamic_problems(c, env).await
}

/// Returns true when everything is fine.
pub async fn run(content: &Content, data_dir: &Path, opts: Options) -> bool {
    let env = CheckEnv::new(
        data_dir.join("verify-target"),
        data_dir.join("verify-scratch"),
    );
    let mut ok = true;
    if opts.only.is_none() {
        for e in &content.load_errors {
            println!("FAIL  {e}");
            ok = false;
        }
    }
    let mut checked = 0;
    let mut all_skipped: BTreeMap<&'static str, usize> = BTreeMap::new();
    for c in &content.challenges {
        if opts.only.as_ref().is_some_and(|o| o != &c.id) {
            continue;
        }
        checked += 1;
        let Dynamic { problems, skipped } =
            challenge_problems(content, c, &env, opts.static_only).await;
        for (kind, n) in &skipped {
            *all_skipped.entry(kind).or_default() += n;
        }
        if problems.is_empty() {
            println!("ok    {}", c.id);
            // Miri first, as before deny checks were.
            for (kind, n) in skipped.iter().rev() {
                println!("      {}", skipped_note(kind, *n));
            }
        } else {
            ok = false;
            println!("FAIL  {}", c.id);
            for p in problems {
                println!("        - {}", p.replace('\n', "\n          "));
            }
        }
    }
    println!("\n{checked} challenge(s) checked.");
    for (kind, n) in all_skipped.iter().rev() {
        println!("{}", skipped_summary(kind, *n, &env.miri_toolchain));
    }

    // Topic coverage: every topic in the curriculum should have a challenge, and vice versa.
    if opts.only.is_none() && !content.topics.is_empty() {
        let used: BTreeSet<&str> = content
            .challenges
            .iter()
            .flat_map(|c| c.topics.iter().map(String::as_str))
            .collect();
        let known: BTreeSet<&str> = content.topics.iter().map(|t| t.id.as_str()).collect();
        let uncovered: Vec<String> = content
            .topics
            .iter()
            .filter(|t| !used.contains(t.id.as_str()))
            .map(|t| format!("L{} {}", t.level, t.id))
            .collect();
        let unknown: Vec<&&str> = used.iter().filter(|t| !known.contains(**t)).collect();
        println!(
            "Topics: {} of {} covered.",
            content.topics.len() - uncovered.len(),
            content.topics.len()
        );
        if !uncovered.is_empty() {
            println!("  Not yet covered: {}", uncovered.join(", "));
            if opts.strict {
                ok = false;
            }
        }
        if !unknown.is_empty() {
            println!(
                "  Used by challenges but missing from coverage/topics.toml: {}",
                unknown
                    .iter()
                    .map(std::string::ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            ok = false;
        }
        // A level marked ready is open to learners: it must be complete.
        for level in content.levels.iter().filter(|l| l.ready) {
            let mut gaps = Vec::new();
            for t in content.topics.iter().filter(|t| t.level == level.level) {
                if !used.contains(t.id.as_str()) {
                    gaps.push(format!("{} has no challenge", t.id));
                }
                if t.title.is_none() || t.links.is_empty() {
                    gaps.push(format!("{} has no title or library links", t.id));
                }
            }
            if !gaps.is_empty() {
                println!(
                    "  Level {} is marked ready but: {}",
                    level.level,
                    gaps.join("; ")
                );
                ok = false;
            }
        }
    }
    ok
}

/// Make the starter's workspace in `dir` as the runner makes a learner's, with only the core
/// tests, and say what's wrong with its history: a tip that isn't the starter's files, or a commit
/// that touches a test file the app copies in or the learner writes.
fn starter_repository_problems(c: &Challenge, dir: &Path) -> Vec<String> {
    let first = c.stages.first().map(|s| s.id.clone());
    if let Err(e) = workspace::create(c, dir, &Vec::from_iter(first)) {
        return vec![format!("could not make the starter's workspace: {e:#}")];
    }
    let Some(history) = &c.history else {
        return Vec::new();
    };
    let mut touchable = c.stage_test_files();
    for s in &c.stages {
        touchable.extend(
            s.test_targets()
                .filter(|t| s.learner_writes(t))
                .map(|t| format!("tests/{t}.rs")),
        );
        touchable.extend(s.checks.iter().filter_map(|check| match check {
            CheckSpec::Regression { test } => Some(format!("tests/{test}.rs")),
            _ => None,
        }));
    }
    let mut problems = tip_problems(
        c,
        dir,
        &format!(
            "the history's tip, branch {}, isn't the starter's files",
            history.checkout
        ),
    );
    match crate::history::paths_in_history(dir) {
        Ok(paths) => {
            let touched: BTreeSet<&String> =
                touchable.iter().filter(|t| paths.contains(*t)).collect();
            for path in touched {
                problems.push(format!(
                    "a commit in the history adds, changes or deletes {path}, a stage's test file: the app copies those in as stages unlock, and a checkout of that commit would overwrite or delete the learner's copy"
                ));
            }
            for path in paths
                .iter()
                .filter(|p| workspace::is_ignored_path(Path::new(p)))
            {
                problems.push(format!(
                    "a commit in the history adds, changes or deletes {path}, which the app never copies into a workspace (it leaves out every Cargo.lock, target/, .git and .DS_Store): a history never tracks one, or the learner starts with it deleted"
                ));
            }
        }
        Err(e) => problems.push(format!("could not read the history: {e:#}")),
    }
    problems
}

/// `Cargo.lock` or a path under `target/`, at the root, in the letter cases the app's own copy
/// and file routes refuse: what the app never copies and ignores in a history's workspace.
fn is_build_output(path: &str) -> bool {
    let first = path.split('/').next().unwrap_or_default();
    (first.eq_ignore_ascii_case("target") && path.contains('/'))
        || path.eq_ignore_ascii_case("Cargo.lock")
}

/// How the files in `dir` differ from its tip, the stage test files and build output aside, as
/// one problem that starts with `what`.
fn tip_problems(c: &Challenge, dir: &Path, what: &str) -> Vec<String> {
    let stage_files = c.stage_test_files();
    let skip = |path: &str| stage_files.iter().any(|f| f == path) || is_build_output(path);
    match crate::history::differences_from_tip(dir, &skip) {
        Ok(found) if found.is_empty() => Vec::new(),
        Ok(found) => vec![format!(
            "{what} (the stage test files aside): {}",
            found.join("; ")
        )],
        Err(e) => vec![format!(
            "could not compare the files with the history: {e:#}"
        )],
    }
}

/// The starter's workspace with every stage unlocked, as a learner's is once they reach the last.
fn workspace_with_every_stage(c: &Challenge, dir: &Path) -> anyhow::Result<()> {
    let first = c.stages.first().map(|s| s.id.clone());
    workspace::create(c, dir, &Vec::from_iter(first))?;
    for s in c.stages.iter().skip(1) {
        workspace::unlock_stage(c, dir, &s.id)?;
    }
    Ok(())
}

/// Lay the solution over a learner's workspace with every stage unlocked. With a
/// `[[solution_history]]` the repository is that history's, and its tip must be the files;
/// without one the solution is uncommitted work on the starter's repository. Returns what's wrong
/// with the solution's history.
fn solution_workspace(c: &Challenge, dir: &Path) -> anyhow::Result<Vec<String>> {
    let Some(history) = &c.solution_history else {
        workspace_with_every_stage(c, dir)?;
        copy_tree(&c.solution_dir(), dir, &|_| false)?;
        return Ok(Vec::new());
    };
    let first = c.stages.first().map(|s| s.id.clone());
    workspace::build(
        c,
        dir,
        &Vec::from_iter(first),
        Some(history),
        Some(&c.solution_dir()),
    )?;
    for s in c.stages.iter().skip(1) {
        workspace::unlock_stage(c, dir, &s.id)?;
    }
    Ok(tip_problems(
        c,
        dir,
        &format!(
            "the solution history's tip, branch {}, isn't the starter with the solution laid over it",
            history.checkout
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Real output from rustc 1.100 for `cargo test --test core --no-run`, as the runner tidies
    // it, on a crate whose `Cargo.toml` has no dependencies. Re-capture these when the
    // toolchain in rust-toolchain.toml is bumped: `missing_crate_named` reads rustc's wording.

    /// `use chrono::{...}` and two `chrono::...` paths in the body.
    const ONLY_CHRONO: &str = "\
error[E0432]: unresolved import `chrono`
 --> tests/core.rs:1:5
  |
1 | use chrono::{Datelike, NaiveDate, Weekday};
  |     ^^^^^^ use of unresolved module or unlinked crate `chrono`
  |
  = help: if you wanted to use a crate named `chrono`, use `cargo add chrono` to add it to your `Cargo.toml`

error[E0433]: cannot find module or crate `chrono` in this scope
  --> tests/core.rs:11:13
   |
11 |     let d = chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
   |             ^^^^^^ use of unresolved module or unlinked crate `chrono`
   |
   = help: if you wanted to use a crate named `chrono`, use `cargo add chrono` to add it to your `Cargo.toml`

error[E0433]: cannot find module or crate `chrono` in this scope
  --> tests/core.rs:13:47
   |
13 |     let v: Vec<_> = (0..3).map(|i| monday() + chrono::Days::new(i)).collect();
   |                                               ^^^^^^ use of unresolved module or unlinked crate `chrono`
   |
   = help: if you wanted to use a crate named `chrono`, use `cargo add chrono` to add it to your `Cargo.toml`

Some errors have detailed explanations: E0432, E0433.
For more information about an error, try `rustc --explain E0432`.
error: could not compile `l7-rota` (test \"core\") due to 3 previous errors";

    /// A `::chrono::...` path, which rustc reports in other words.
    const ROOTED_CHRONO: &str = "\
error[E0433]: cannot find `chrono` in the list of imported crates
 --> tests/core.rs:6:17
  |
6 |     d.day() + ::chrono::Days::new(1).len()
  |                 ^^^^^^ could not find `chrono` in the list of imported crates

For more information about this error, try `rustc --explain E0433`.
error: could not compile `l7-rota` (test \"core\") due to 1 previous error";

    /// `use chrono;` and `use ::chrono;`, which rustc labels "no external crate".
    const USE_CHRONO_ALONE: &str = "\
error[E0432]: unresolved import `chrono`
 --> tests/core.rs:1:5
  |
1 | use chrono;
  |     ^^^^^^ no external crate `chrono`

error[E0432]: unresolved import `chrono`
 --> tests/core.rs:2:5
  |
2 | use ::chrono;
  |     ^^------
  |       |
  |       no external crate `chrono`

For more information about this error, try `rustc --explain E0432`.
error: could not compile `l7-rota` (test \"core\") due to 2 previous errors";

    /// `chrono` is missing, and so is a function the library should have.
    const CHRONO_AND_A_MISSING_ITEM: &str = "\
error[E0432]: unresolved import `l7_rota::week_of_shifts`
 --> tests/core.rs:2:5
  |
2 | use l7_rota::week_of_shifts;
  |     ^^^^^^^^^--------------
  |              |
  |              no `week_of_shifts` in the root

error[E0432]: unresolved import `chrono`
 --> tests/core.rs:1:5
  |
1 | use chrono::NaiveDate;
  |     ^^^^^^ use of unresolved module or unlinked crate `chrono`
  |
  = help: if you wanted to use a crate named `chrono`, use `cargo add chrono` to add it to your `Cargo.toml`

For more information about this error, try `rustc --explain E0432`.
error: could not compile `l7-rota` (test \"core\") due to 2 previous errors";

    /// `chrono` and `rand` are both missing.
    const CHRONO_AND_RAND: &str = "\
error[E0433]: cannot find module or crate `rand` in this scope
 --> tests/core.rs:2:5
  |
2 | use rand::rngs::StdRng;
  |     ^^^^ use of unresolved module or unlinked crate `rand`
  |
  = help: if you wanted to use a crate named `rand`, use `cargo add rand` to add it to your `Cargo.toml`

error[E0432]: unresolved import `chrono`
 --> tests/core.rs:1:5
  |
1 | use chrono::NaiveDate;
  |     ^^^^^^ use of unresolved module or unlinked crate `chrono`
  |
  = help: if you wanted to use a crate named `chrono`, use `cargo add chrono` to add it to your `Cargo.toml`

Some errors have detailed explanations: E0432, E0433.
For more information about an error, try `rustc --explain E0432`.
error: could not compile `l7-rota` (test \"core\") due to 2 previous errors";

    /// One `use` tree with a missing crate and a missing module: rustc reports both in one
    /// diagnostic, and only one of its labels names a crate.
    const MERGED_USE_TREE: &str = "\
error[E0432]: unresolved imports `chrono`, `crate::nope`
 --> tests/core.rs:1:6
  |
1 | use {chrono::Weekday, crate::nope::X};
  |      ^^^^^^                  ^^^^ could not find `nope` in the crate root
  |      |
  |      use of unresolved module or unlinked crate `chrono`
  |
  = help: if you wanted to use a crate named `chrono`, use `cargo add chrono` to add it to your `Cargo.toml`

For more information about this error, try `rustc --explain E0432`.
error: could not compile `l7-rota` (test \"core\") due to 1 previous error";

    /// A package whose name has a hyphen, as rustc names the crate.
    const TRACING_SUBSCRIBER: &str = "\
error[E0432]: unresolved import `tracing_subscriber`
 --> tests/core.rs:1:5
  |
1 | use tracing_subscriber::fmt;
  |     ^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `tracing_subscriber`
  |
  = help: if you wanted to use a crate named `tracing_subscriber`, use `cargo add tracing_subscriber` to add it to your `Cargo.toml`

For more information about this error, try `rustc --explain E0432`.
error: could not compile `l7-rota` (test \"core\") due to 1 previous error";

    /// Errors and warnings together. rustc printed the two warnings after both errors; the
    /// second warning's block is moved here between the errors, to check that a warning ends
    /// one diagnostic without starting an error, wherever it falls.
    const WITH_WARNINGS: &str = "\
error[E0432]: unresolved import `chrono`
 --> tests/core.rs:2:5
  |
2 | use chrono::NaiveDate;
  |     ^^^^^^ use of unresolved module or unlinked crate `chrono`
  |
  = help: if you wanted to use a crate named `chrono`, use `cargo add chrono` to add it to your `Cargo.toml`

warning: unnecessary parentheses around assigned value
 --> tests/core.rs:7:13
  |
7 |     let _ = (chrono::Days::new(1));
  |             ^                    ^
  |
  = note: `#[warn(unused_parens)]` (part of `#[warn(unused)]`) on by default
help: remove these parentheses
  |
7 -     let _ = (chrono::Days::new(1));
7 +     let _ = chrono::Days::new(1);
  |

error[E0433]: cannot find module or crate `chrono` in this scope
 --> tests/core.rs:7:14
  |
7 |     let _ = (chrono::Days::new(1));
  |              ^^^^^^ use of unresolved module or unlinked crate `chrono`
  |
  = help: if you wanted to use a crate named `chrono`, use `cargo add chrono` to add it to your `Cargo.toml`

warning: unknown lint: `not_a_real_lint`
 --> tests/core.rs:1:9
  |
1 | #![warn(not_a_real_lint)]
  |         ^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unknown_lints)]` on by default

Some errors have detailed explanations: E0432, E0433.
For more information about an error, try `rustc --explain E0432`.
warning: `l7-rota` (test \"core\") generated 2 warnings
error: could not compile `l7-rota` (test \"core\") due to 2 previous errors; 2 warnings emitted";

    /// A syntax error, which has no error code, beside the missing crate.
    const SYNTAX_ERROR: &str = "\
error: expected `;`, found keyword `let`
 --> tests/core.rs:5:36
  |
5 |     let _: Option<NaiveDate> = None
  |                                    ^ help: add `;` here
6 |     let x = 1;
  |     --- unexpected token

error[E0432]: unresolved import `chrono`
 --> tests/core.rs:1:5
  |
1 | use chrono::NaiveDate;
  |     ^^^^^^ use of unresolved module or unlinked crate `chrono`
  |
  = help: if you wanted to use a crate named `chrono`, use `cargo add chrono` to add it to your `Cargo.toml`

For more information about this error, try `rustc --explain E0432`.
error: could not compile `l7-rota` (test \"core\") due to 2 previous errors";

    fn chrono() -> Vec<String> {
        vec!["chrono".to_string()]
    }

    #[test]
    fn a_build_missing_only_listed_crates_is_accepted() {
        assert_eq!(only_missing_crates(ONLY_CHRONO, &chrono()), Ok(()));
        assert_eq!(only_missing_crates(ROOTED_CHRONO, &chrono()), Ok(()));
        assert_eq!(only_missing_crates(USE_CHRONO_ALONE, &chrono()), Ok(()));
        let both = vec!["chrono".to_string(), "rand".to_string()];
        assert_eq!(only_missing_crates(CHRONO_AND_RAND, &both), Ok(()));
        assert_eq!(
            starter_core_problem(Kind::Write, Outcome::BuildError, ONLY_CHRONO, &chrono()),
            None
        );
    }

    #[test]
    fn an_unrelated_error_beside_the_missing_crate_is_rejected() {
        let err = only_missing_crates(CHRONO_AND_A_MISSING_ITEM, &chrono()).unwrap_err();
        assert!(
            err.contains("unresolved import `l7_rota::week_of_shifts`"),
            "{err}"
        );
        let problem = starter_core_problem(
            Kind::Write,
            Outcome::BuildError,
            CHRONO_AND_A_MISSING_ITEM,
            &chrono(),
        );
        assert!(problem.is_some_and(|p| p.contains("week_of_shifts")));
    }

    #[test]
    fn a_missing_crate_that_is_not_listed_is_rejected() {
        let err = only_missing_crates(CHRONO_AND_RAND, &chrono()).unwrap_err();
        assert!(err.contains("`rand` is missing too"), "{err}");
        let problem =
            starter_core_problem(Kind::Write, Outcome::BuildError, CHRONO_AND_RAND, &chrono());
        assert!(problem.is_some_and(|p| p.contains("`rand` is missing too")));
    }

    #[test]
    fn learner_adds_on_a_kind_it_does_not_apply_to_is_rejected() {
        for kind in [
            Kind::Refactor,
            Kind::Extend,
            Kind::FixCompile,
            Kind::Capstone,
        ] {
            let problem = learner_adds_kind_problem(kind, &chrono());
            assert!(
                problem.is_some_and(|p| p.contains("only for write")),
                "{kind:?}"
            );
            assert_eq!(learner_adds_kind_problem(kind, &[]), None);
        }
        for kind in [Kind::Write, Kind::FixBug, Kind::Issue] {
            assert_eq!(learner_adds_kind_problem(kind, &chrono()), None);
        }
    }

    #[test]
    fn use_of_an_unlisted_crate_alone_names_that_crate() {
        let rand = vec!["rand".to_string()];
        let err = only_missing_crates(USE_CHRONO_ALONE, &rand).unwrap_err();
        assert!(err.contains("`chrono` is missing too"), "{err}");
    }

    #[test]
    fn a_missing_module_in_the_same_use_tree_is_rejected() {
        let err = only_missing_crates(MERGED_USE_TREE, &chrono()).unwrap_err();
        assert!(err.contains("crate::nope"), "{err}");
    }

    #[test]
    fn a_hyphenated_package_matches_its_crate_name() {
        let listed = vec!["tracing-subscriber".to_string()];
        assert_eq!(only_missing_crates(TRACING_SUBSCRIBER, &listed), Ok(()));
    }

    #[test]
    fn warnings_between_the_errors_are_ignored() {
        assert_eq!(only_missing_crates(WITH_WARNINGS, &chrono()), Ok(()));
    }

    #[test]
    fn an_error_with_no_code_is_rejected() {
        let err = only_missing_crates(SYNTAX_ERROR, &chrono()).unwrap_err();
        assert!(err.contains("expected `;`"), "{err}");
    }

    #[test]
    fn with_the_crates_added_the_core_tests_must_build_and_fail() {
        assert_eq!(
            crates_added_problem(Some((Outcome::Failed, String::new())), &chrono()),
            None
        );
        let broken = crates_added_problem(
            Some((
                Outcome::BuildError,
                "error[E0425]: cannot find function".into(),
            )),
            &chrono(),
        );
        assert!(broken.is_some_and(|p| p.contains("still don't build") && p.contains("E0425")));
        let passing = crates_added_problem(Some((Outcome::Passed, String::new())), &chrono());
        assert!(passing.is_some_and(|p| p.contains("Passed")));
        let no_manifest = crates_added_problem(None, &chrono());
        assert!(no_manifest.is_some_and(|p| p.contains("no Cargo.toml")));
    }

    #[test]
    fn output_with_no_compiler_error_is_rejected() {
        let err =
            only_missing_crates("The build took too long and was stopped.", &chrono()).unwrap_err();
        assert!(err.contains("no compiler error"), "{err}");
    }

    #[test]
    fn a_starter_that_builds_despite_learner_adds_is_rejected() {
        let problem = starter_core_problem(Kind::Write, Outcome::Failed, "", &chrono());
        assert!(problem.is_some_and(|p| p.contains("build without it")));
    }

    #[test]
    fn without_learner_adds_a_write_starter_must_still_build() {
        assert!(starter_core_problem(Kind::Write, Outcome::BuildError, ONLY_CHRONO, &[]).is_some());
        assert_eq!(
            starter_core_problem(Kind::Write, Outcome::Failed, "", &[]),
            None
        );
        assert!(starter_core_problem(Kind::FixCompile, Outcome::Failed, "", &[]).is_some());
    }

    fn stage_with(checks: Vec<CheckSpec>, files: &[(&str, &[&str])]) -> Stage {
        Stage {
            id: "stretch2".into(),
            title: "Stretch".into(),
            checks,
            brief: String::new(),
            hints: Vec::new(),
            walkthrough: String::new(),
            test_names: files
                .iter()
                .map(|(f, names)| {
                    (
                        (*f).to_string(),
                        names.iter().map(|n| (*n).to_string()).collect(),
                    )
                })
                .collect(),
        }
    }

    #[test]
    fn every_test_target_needs_tests_in_the_starter() {
        let checks = vec![
            CheckSpec::Test {
                target: None,
                features: Vec::new(),
                no_default_features: false,
            },
            CheckSpec::Test {
                target: Some("stretch2_serde".into()),
                features: vec!["serde".into()],
                no_default_features: false,
            },
        ];
        let complete = stage_with(
            checks.clone(),
            &[
                ("stretch2", &["plain"]),
                ("stretch2_serde", &["round_trips"]),
            ],
        );
        let no_solution = Path::new("no/such/solution/tests");
        assert_eq!(
            test_target_problems(&complete, no_solution),
            Vec::<String>::new()
        );
        let empty = stage_with(checks, &[("stretch2", &["plain"]), ("stretch2_serde", &[])]);
        assert_eq!(
            test_target_problems(&empty, no_solution),
            ["stretch2: starter/tests/stretch2_serde.rs has no tests"]
        );
    }

    #[test]
    fn a_target_only_the_solution_has_is_one_the_learner_writes() {
        let solution = tempfile::tempdir().unwrap();
        let checks = vec![
            CheckSpec::default_test(),
            CheckSpec::Test {
                target: Some("card_text".into()),
                features: Vec::new(),
                no_default_features: false,
            },
        ];
        // card_text isn't in the starter, so it has no entry in test_names.
        let stage = stage_with(checks, &[("stretch2", &["plain"])]);
        assert_eq!(
            test_target_problems(&stage, solution.path()),
            [
                "stretch2: tests/card_text.rs is in neither starter/tests nor solution/tests: put it in the starter, or in the solution if the learner writes it"
            ]
        );
        std::fs::write(solution.path().join("card_text.rs"), "// nothing yet\n").unwrap();
        assert_eq!(
            test_target_problems(&stage, solution.path()),
            ["stretch2: solution/tests/card_text.rs, which the learner writes, has no tests"]
        );
        std::fs::write(
            solution.path().join("card_text.rs"),
            "#[test]\nfn shows_the_stamps() {}\n",
        )
        .unwrap();
        assert_eq!(
            test_target_problems(&stage, solution.path()),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_stage_own_tests_must_be_in_the_starter_even_if_the_solution_has_them() {
        let solution = tempfile::tempdir().unwrap();
        std::fs::write(
            solution.path().join("stretch2.rs"),
            "#[test]\nfn plain() {}\n",
        )
        .unwrap();
        let stage = stage_with(vec![CheckSpec::default_test()], &[]);
        assert_eq!(
            test_target_problems(&stage, solution.path()),
            [
                "stretch2: starter/tests/stretch2.rs is missing: a stage's own tests go in the starter, and only a file named by target can be one the learner writes"
            ]
        );
    }

    #[test]
    fn a_stage_without_a_test_check_needs_no_test_file() {
        let s = stage_with(vec![CheckSpec::Fmt], &[]);
        assert_eq!(
            test_target_problems(&s, Path::new("no/such/solution/tests")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn target_and_features_are_only_for_a_test_check() {
        let toml = r#"
[[stage]]
id = "core"
title = "Core"

[[stage]]
id = "stretch2"
title = "Stretch"
checks = [
  { kind = "test", target = "stretch2_serde", features = ["serde"] },
  { kind = "clippy", features = ["serde"] },
  { kind = "regression", test = "regression", target = "other" },
  { kind = "miri", target = "stretch2_ub", features = ["serde"], starter_fails = true },
  { kind = "test", starter_fails = true },
]
"#;
        assert_eq!(
            test_key_problems(toml),
            [
                "stretch2: a clippy check can't take features: only a test or miri check can",
                "stretch2: a regression check can't take target: only a test or miri check can",
                "stretch2: a test check can't take starter_fails: only a miri check can",
            ]
        );
    }

    fn miri() -> CheckSpec {
        CheckSpec::Miri {
            target: None,
            features: Vec::new(),
            no_default_features: false,
            starter_fails: false,
        }
    }

    #[test]
    fn a_stage_with_only_miri_checks_is_rejected() {
        let only_miri = stage_with(vec![miri(), miri()], &[("stretch2", &["plain"])]);
        assert_eq!(
            skippable_only_problem(&only_miri).as_deref(),
            Some(
                "stretch2: every check is a miri check, which is skipped where Miri isn't installed: add a check of another kind, such as { kind = \"test\" }, so the stage can pass without it"
            )
        );
        let with_tests = stage_with(
            vec![CheckSpec::default_test(), miri()],
            &[("stretch2", &["plain"])],
        );
        assert_eq!(skippable_only_problem(&with_tests), None);
        let with_a_lint = stage_with(vec![miri(), CheckSpec::Clippy], &[]);
        assert_eq!(skippable_only_problem(&with_a_lint), None);
    }

    fn deny() -> CheckSpec {
        CheckSpec::Deny {
            checks: vec!["licenses".into()],
        }
    }

    #[test]
    fn a_stage_with_only_deny_checks_or_only_deny_and_miri_checks_is_rejected() {
        let only_deny = stage_with(vec![deny()], &[]);
        assert_eq!(
            skippable_only_problem(&only_deny).as_deref(),
            Some(
                "stretch2: every check is a deny check, which is skipped where cargo-deny isn't installed: add a check of another kind, such as { kind = \"test\" }, so the stage can pass without it"
            )
        );
        let both = stage_with(vec![miri(), deny()], &[("stretch2", &["plain"])]);
        assert_eq!(
            skippable_only_problem(&both).as_deref(),
            Some(
                "stretch2: every check is a miri or deny check, which is skipped where Miri or cargo-deny isn't installed: add a check of another kind, such as { kind = \"test\" }, so the stage can pass without it"
            )
        );
        let with_tests = stage_with(
            vec![CheckSpec::default_test(), deny()],
            &[("stretch2", &["plain"])],
        );
        assert_eq!(skippable_only_problem(&with_tests), None);
    }

    #[test]
    fn a_stage_without_its_skippable_checks_keeps_the_rest_in_order() {
        let stage = stage_with(
            vec![deny(), CheckSpec::default_test(), miri(), CheckSpec::Clippy],
            &[],
        );
        assert_eq!(skippable_kinds(&stage), ["miri", "deny"]);
        let rest = without_skippable(&stage);
        assert_eq!(skippable_kinds(&rest), Vec::<&str>::new());
        assert!(matches!(
            rest.checks.as_slice(),
            [CheckSpec::Test { .. }, CheckSpec::Clippy]
        ));
        assert_eq!(
            needs_an_ordinary_check(&["deny"]),
            "A stage needs an ordinary check its starter fails: a deny check is skipped where cargo-deny isn't installed, so a stage only cargo-deny fails on the starter could be passed without changing anything."
        );
    }

    #[test]
    fn a_skipped_deny_check_is_counted_in_words() {
        assert_eq!(
            skipped_note("deny", 1),
            "(1 deny check skipped: cargo-deny isn't installed here)"
        );
        assert_eq!(
            skipped_summary("deny", 2, "nightly-2026-12-23"),
            format!(
                "cargo-deny isn't installed here, so 2 deny checks were skipped. Install it with: cargo install --locked cargo-deny@{}",
                checks::pinned_cargo_deny()
            )
        );
    }

    #[test]
    fn a_check_with_a_key_its_kind_does_not_have_is_rejected() {
        let toml = r#"
[[stage]]
id = "core"
title = "Core"
checks = [
  { kind = "test", target = "core_nodefault", no_default_features = true },
  { kind = "test", nodefault = true },
  { kind = "clippy", no_default_features = true },
  { kind = "fmt", checks = ["bans"] },
  { kind = "deny", checks = ["bans"], target = "x" },
  { kind = "unit", strict = true },
  { kind = "answer", file = "ANSWER.txt", expect = "3", message = "x" },
]
"#;
        assert_eq!(
            test_key_problems(toml),
            [
                "core: a test check has no key nodefault: it takes target, features and no_default_features",
                "core: a clippy check can't take no_default_features: only a test or miri check can",
                "core: a fmt check can't take checks: only a deny check can",
                "core: a deny check can't take target: only a test or miri check can",
                "core: a unit check has no key strict: it takes none besides kind",
                "core: an answer check can't take message: only a source check can",
            ]
        );
    }

    /// A challenge whose core stage has a test and a deny check: the starter's `one()` is wrong
    /// and it depends on a GPL crate; `deny.toml` is the starter's and the solution's policy.
    fn deny_challenge(root: &Path, starter_deny: Option<&str>, solution_deny: &str) -> Challenge {
        use crate::history::fixture::put;
        let dir = root.join("l11-deps");
        put(
            &dir,
            "challenge.toml",
            "id = \"l11-deps\"\ntitle = \"Deps\"\nlevel = 11\nkind = \"fix-bug\"\nsummary = \"s\"\nestimate_minutes = 60\n\n[[stage]]\nid = \"core\"\ntitle = \"Core\"\nchecks = [{ kind = \"test\" }, { kind = \"deny\", checks = [\"licenses\"] }]\n",
        );
        let starter = dir.join("starter");
        put(
            &starter,
            "Cargo.toml",
            "[package]\nname = \"deps\"\nversion = \"0.1.0\"\nedition = \"2021\"\nlicense = \"MIT\"\n\n[dependencies]\ncopyleft = { path = \"vendor/copyleft\" }\n\n[workspace]\nexclude = [\"vendor\"]\n",
        );
        put(&starter, "src/lib.rs", "pub fn one() -> u32 {\n    2\n}\n");
        put(
            &starter,
            "tests/core.rs",
            "#[test]\nfn one_is_one() {\n    assert_eq!(deps::one(), 1);\n}\n",
        );
        put(
            &starter,
            "vendor/copyleft/Cargo.toml",
            "[package]\nname = \"copyleft\"\nversion = \"0.1.0\"\nedition = \"2021\"\nlicense = \"GPL-3.0-only\"\n",
        );
        put(&starter, "vendor/copyleft/src/lib.rs", "");
        if let Some(text) = starter_deny {
            put(&starter, "deny.toml", text);
        }
        put(
            &dir,
            "solution/src/lib.rs",
            "pub fn one() -> u32 {\n    1\n}\n",
        );
        put(&dir, "solution/deny.toml", solution_deny);
        let content = Content::load(root).unwrap();
        assert!(content.load_errors.is_empty(), "{:?}", content.load_errors);
        content.get("l11-deps").unwrap().clone()
    }

    const ALLOWS_GPL: &str = "[licenses]\nallow = [\"MIT\", \"GPL-3.0-only\"]\n";
    const ONLY_MIT: &str = "[licenses]\nallow = [\"MIT\"]\n";

    fn verify_env(root: &Path) -> CheckEnv {
        CheckEnv::new(root.join("target"), root.join("scratch"))
    }

    #[tokio::test]
    async fn verify_runs_a_deny_check_that_fails_on_the_starter_and_passes_on_the_solution() {
        let root = tempfile::tempdir().unwrap();
        let c = deny_challenge(root.path(), None, ALLOWS_GPL);
        let found = dynamic_problems(&c, &verify_env(root.path())).await;
        assert_eq!(found.problems, Vec::<String>::new());
        assert!(found.skipped.is_empty(), "{:?}", found.skipped);
    }

    #[tokio::test]
    async fn verify_rejects_a_deny_check_the_starter_already_passes() {
        let root = tempfile::tempdir().unwrap();
        let c = deny_challenge(root.path(), Some(ALLOWS_GPL), ALLOWS_GPL);
        let found = dynamic_problems(&c, &verify_env(root.path())).await;
        assert_eq!(
            found.problems,
            [
                "core: the deny check \"cargo deny check licenses\" already passes on the starter, so it shows nothing: give the starter a dependency the stage's policy rejects, or no deny.toml yet. Either way the learner writes deny.toml, and cargo deny passes on any policy it accepts, so pin the policy itself too, with a source check on deny.toml or a test"
            ]
        );
    }

    #[tokio::test]
    async fn verify_rejects_a_solution_that_fails_its_deny_check() {
        let root = tempfile::tempdir().unwrap();
        let c = deny_challenge(root.path(), None, ONLY_MIT);
        let found = dynamic_problems(&c, &verify_env(root.path())).await;
        assert_eq!(found.problems.len(), 1, "{:?}", found.problems);
        assert!(
            found.problems[0].starts_with(
                "solution fails core / cargo deny check licenses: Failed \nerror[rejected]: failed to satisfy license requirements"
            ),
            "{:?}",
            found.problems
        );
    }

    #[tokio::test]
    async fn verify_counts_the_deny_checks_it_skipped_where_cargo_deny_is_missing() {
        let root = tempfile::tempdir().unwrap();
        let c = deny_challenge(root.path(), Some(ALLOWS_GPL), ALLOWS_GPL);
        let env = CheckEnv {
            deny_subcommand: "deny-not-installed-here".into(),
            ..verify_env(root.path())
        };
        let found = dynamic_problems(&c, &env).await;
        // Not run, so it can't be said to pass on the starter, and counted once though it was
        // skipped on the starter and on the solution.
        assert_eq!(found.problems, Vec::<String>::new());
        assert_eq!(found.skipped.get("deny"), Some(&1));
    }

    #[test]
    fn a_miri_check_needs_tests_and_a_plain_target_as_a_test_check_does() {
        let no_solution = Path::new("no/such/solution/tests");
        let stage = stage_with(
            vec![CheckSpec::default_test(), miri()],
            &[("stretch2", &[])],
        );
        assert_eq!(
            test_target_problems(&stage, no_solution),
            ["stretch2: starter/tests/stretch2.rs has no tests"]
        );
        let stage = stage_with(
            vec![CheckSpec::Miri {
                target: Some("ub.rs".into()),
                features: Vec::new(),
                no_default_features: false,
                starter_fails: false,
            }],
            &[],
        );
        assert_eq!(
            test_target_name_problems(&[stage]),
            [
                "stretch2: the test target \"ub.rs\" must be a file name in tests/ without .rs, such as stretch2_serde"
            ]
        );
    }

    #[test]
    fn starter_fails_wants_a_finding_from_miri_not_any_failure() {
        // As nightly-2026-12-23 prints them.
        for found in [
            "error: Undefined Behavior: memory access failed: attempting to access 4 bytes",
            "error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `race` and (2) non-atomic read on thread `unnamed-2` at alloc37",
            "error: Undefined Behavior: attempting a write access using <134705> at alloc42173[0x0], but that tag does not exist in the borrow stack for this location",
            "error: Undefined Behavior: write access through <131826> at alloc41318[0x0] is forbidden",
            "error: memory leaked: alloc42630 (Rust heap, size: 4, align: 4), allocated here:",
        ] {
            assert!(miri_found_something(found), "{found}");
        }
        assert!(miri_found_something("error: a thread deadlocked"));
        for not_found in [
            "error: abnormal termination: the program aborted execution",
            "error: unsupported operation: `open` not available when isolation is enabled",
            "assertion `left == right` failed",
            "Miri was stopped after 300 seconds.",
        ] {
            assert!(!miri_found_something(not_found), "{not_found}");
        }
    }

    fn item(status: Outcome, output: &str) -> checks::CheckItem {
        checks::CheckItem {
            kind: "test",
            title: "Tests".into(),
            status,
            tests: Vec::new(),
            output: output.into(),
            waiting: false,
        }
    }

    #[test]
    fn a_starter_with_a_miri_only_bug_must_fail_an_ordinary_check_itself() {
        // Tests that don't build, and a clippy check waiting on them: nothing failed on its own.
        let unbuilt = [
            item(
                Outcome::BuildError,
                "error[E0425]: cannot find function `last`",
            ),
            checks::CheckItem::waiting("clippy", "Clippy is clean".into()),
        ];
        assert!(!fails_an_ordinary_check(&unbuilt));
        // A source check that fails, beside the same build error, is enough.
        let pinned = [
            item(Outcome::BuildError, "error[E0425]"),
            item(Outcome::Failed, "src/stretch3.rs still has `unsafe`."),
        ];
        assert!(fails_an_ordinary_check(&pinned));
        // So is a test that builds and fails.
        assert!(fails_an_ordinary_check(&[item(Outcome::Failed, "")]));
    }

    #[test]
    fn a_stage_without_miri_keeps_its_other_checks_in_order() {
        let stage = stage_with(
            vec![CheckSpec::default_test(), miri(), CheckSpec::Clippy],
            &[],
        );
        assert_eq!(skippable_kinds(&stage), ["miri"]);
        let rest = without_skippable(&stage);
        assert_eq!(skippable_kinds(&rest), Vec::<&str>::new());
        assert!(matches!(
            rest.checks.as_slice(),
            [CheckSpec::Test { .. }, CheckSpec::Clippy]
        ));
    }

    #[test]
    fn a_skipped_miri_check_is_counted_in_words() {
        assert_eq!(
            skipped_note("miri", 1),
            "(1 miri check skipped: Miri didn't run here)"
        );
        assert_eq!(
            skipped_note("miri", 3),
            "(3 miri checks skipped: Miri didn't run here)"
        );
        // Both reasons Miri doesn't run get their command: not installed, or no standard library.
        let summary = skipped_summary("miri", 2, "nightly-2026-12-23");
        assert!(summary.starts_with("Miri didn't run here, so 2 miri checks were skipped."));
        assert!(summary.contains(
            "rustup toolchain install nightly-2026-12-23 --profile minimal --component miri,rust-src"
        ));
        assert!(summary.contains("cargo +nightly-2026-12-23 miri setup"));
    }

    #[test]
    fn a_test_target_must_be_a_plain_file_stem() {
        let target = |t: &str| CheckSpec::Test {
            target: Some(t.into()),
            features: Vec::new(),
            no_default_features: false,
        };
        let stages = [
            stage_with(vec![target("stretch2_serde")], &[]),
            stage_with(
                vec![target("serde/stretch2"), target("stretch2_serde.rs")],
                &[],
            ),
            stage_with(vec![target(r"serde\stretch2")], &[]),
            stage_with(vec![target(""), target(".."), target(".")], &[]),
        ];
        assert_eq!(
            test_target_name_problems(&stages),
            [
                "stretch2: the test target \"serde/stretch2\" must be a file name in tests/ without .rs, such as stretch2_serde",
                "stretch2: the test target \"stretch2_serde.rs\" must be a file name in tests/ without .rs, such as stretch2_serde",
                "stretch2: the test target \"serde\\stretch2\" must be a file name in tests/ without .rs, such as stretch2_serde",
                "stretch2: the test target \"\" must be a file name in tests/ without .rs, such as stretch2_serde",
                "stretch2: the test target \"..\" must be a file name in tests/ without .rs, such as stretch2_serde",
                "stretch2: the test target \".\" must be a file name in tests/ without .rs, such as stretch2_serde",
            ]
        );
    }

    #[test]
    fn a_test_target_must_not_be_a_stage_id() {
        let mut core = stage_with(Vec::new(), &[]);
        core.id = "core".into();
        let stretch = stage_with(
            vec![
                CheckSpec::Test {
                    target: Some("stretch2".into()),
                    features: Vec::new(),
                    no_default_features: false,
                },
                CheckSpec::Test {
                    target: Some("core".into()),
                    features: vec!["serde".into()],
                    no_default_features: false,
                },
            ],
            &[],
        );
        assert_eq!(
            test_target_name_problems(&[core, stretch]),
            [
                "stretch2: the test target \"stretch2\" is a stage's id, so its file is that stage's tests: leave target out to run this stage's own tests, or name another file",
                "stretch2: the test target \"core\" is a stage's id, so its file is that stage's tests: leave target out to run this stage's own tests, or name another file",
            ]
        );
    }

    use crate::history::fixture;

    /// The fixture challenge, loaded; `edit` changes its folder first.
    fn greeter(root: &Path, history: &str, edit: impl FnOnce(&Path)) -> Challenge {
        let dir = fixture::write(root, history);
        edit(&dir);
        let content = Content::load(root).unwrap();
        assert!(content.load_errors.is_empty(), "{:?}", content.load_errors);
        content.get("l11-greeter").unwrap().clone()
    }

    #[test]
    fn a_history_that_ends_in_the_starter_is_accepted() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(dir.path(), fixture::HISTORY, |_| {});
        let ws = dir.path().join("work");
        assert_eq!(starter_repository_problems(&c, &ws), Vec::<String>::new());
        assert_eq!(fixture::git(&ws, &["rev-parse", "HEAD"]), fixture::SHOUT);
    }

    #[test]
    fn a_history_whose_tip_differs_from_the_starter_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(dir.path(), fixture::HISTORY, |c| {
            fixture::put(&c.join("starter"), "src/lib.rs", "// not the tip\n");
            fixture::put(&c.join("starter"), "NOTES.md", "notes\n");
            std::fs::remove_file(c.join("starter/README.md")).unwrap();
        });
        let problems = starter_repository_problems(&c, &dir.path().join("work"));
        assert_eq!(
            problems,
            [
                "the history's tip, branch shout, isn't the starter's files (the stage test files aside): README.md is at the tip but not in the files; src/lib.rs differs; NOTES.md is in the files but not at the tip"
            ]
        );
    }

    #[test]
    fn a_patch_that_does_not_apply_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(dir.path(), fixture::HISTORY, |c| {
            let patch = c.join("history/shout/0001-Add-shout.patch");
            let text = std::fs::read_to_string(&patch).unwrap();
            std::fs::write(&patch, text.replace(" pub fn greet", " pub fn welcome")).unwrap();
        });
        let problems = starter_repository_problems(&c, &dir.path().join("work"));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("could not make the starter's workspace: history/shout/0001-Add-shout.patch doesn't apply: "),
            "{problems:?}"
        );
    }

    const ADDS_A_STAGE_FILE: &str = "From 0000000000000000000000000000000000000000 Mon Sep 17 00:00:00 2001\nFrom: Chen Wei <chen@example.com>\nDate: Sat, 7 Mar 2026 10:00:00 +0800\nSubject: [PATCH] Try a test\n\n---\n tests/stretch1.rs | 1 +\n 1 file changed, 1 insertion(+)\n create mode 100644 tests/stretch1.rs\n\ndiff --git a/tests/stretch1.rs b/tests/stretch1.rs\nnew file mode 100644\nindex 0000000..2c3c5b5\n--- /dev/null\n+++ b/tests/stretch1.rs\n@@ -0,0 +1 @@\n+// old\n";
    const DELETES_IT: &str = "From 0000000000000000000000000000000000000000 Mon Sep 17 00:00:00 2001\nFrom: Chen Wei <chen@example.com>\nDate: Sat, 7 Mar 2026 10:05:00 +0800\nSubject: [PATCH] Drop the test\n\n---\n tests/stretch1.rs | 1 -\n 1 file changed, 1 deletion(-)\n delete mode 100644 tests/stretch1.rs\n\ndiff --git a/tests/stretch1.rs b/tests/stretch1.rs\ndeleted file mode 100644\nindex 2c3c5b5..0000000\n--- a/tests/stretch1.rs\n+++ /dev/null\n@@ -1 +0,0 @@\n-// old\n";

    /// A patch by Chen Wei that adds `path` holding one line.
    fn adds(path: &str, subject: &str) -> String {
        format!(
            "From 0000000000000000000000000000000000000000 Mon Sep 17 00:00:00 2001\nFrom: Chen Wei <chen@example.com>\nDate: Sat, 7 Mar 2026 10:00:00 +0800\nSubject: [PATCH] {subject}\n\n---\n {path} | 1 +\n 1 file changed, 1 insertion(+)\n create mode 100644 {path}\n\ndiff --git a/{path} b/{path}\nnew file mode 100644\nindex 0000000..2c3c5b5\n--- /dev/null\n+++ b/{path}\n@@ -0,0 +1 @@\n+// old\n"
        )
    }

    #[test]
    fn a_history_that_tracks_build_output_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(dir.path(), fixture::HISTORY, |c| {
            fixture::put(
                c,
                "history/shout/0002-Lock.patch",
                &adds("Cargo.lock", "Lock"),
            );
            fixture::put(
                c,
                "history/shout/0003-Build.patch",
                &adds("target/debug/x", "Build"),
            );
        });
        let problems = starter_repository_problems(&c, &dir.path().join("work"));
        assert_eq!(
            problems,
            [
                "the history's tip, branch shout, isn't the starter's files (the stage test files aside): Cargo.lock is at the tip but not in the files; target/debug/x is at the tip but not in the files",
                "a commit in the history adds, changes or deletes Cargo.lock, which the app never copies into a workspace (it leaves out every Cargo.lock, target/, .git and .DS_Store): a history never tracks one, or the learner starts with it deleted",
                "a commit in the history adds, changes or deletes target/debug/x, which the app never copies into a workspace (it leaves out every Cargo.lock, target/, .git and .DS_Store): a history never tracks one, or the learner starts with it deleted",
            ]
        );
    }

    #[test]
    fn a_history_that_touches_a_stage_test_file_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(dir.path(), fixture::HISTORY, |c| {
            fixture::put(c, "history/shout/0002-Try-a-test.patch", ADDS_A_STAGE_FILE);
            fixture::put(c, "history/shout/0003-Drop-the-test.patch", DELETES_IT);
        });
        let problems = starter_repository_problems(&c, &dir.path().join("work"));
        assert_eq!(
            problems,
            [
                "a commit in the history adds, changes or deletes tests/stretch1.rs, a stage's test file: the app copies those in as stages unlock, and a checkout of that commit would overwrite or delete the learner's copy"
            ]
        );
    }

    #[test]
    fn the_patch_named_is_the_one_that_does_not_apply_in_a_run_by_one_author() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(dir.path(), fixture::HISTORY, |c| {
            fixture::put(c, "history/shout/0002-Try-a-test.patch", ADDS_A_STAGE_FILE);
            let broken = DELETES_IT.replace("-// old", "-// older");
            fixture::put(c, "history/shout/0003-Drop-the-test.patch", &broken);
        });
        let problems = starter_repository_problems(&c, &dir.path().join("work"));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("could not make the starter's workspace: history/shout/0003-Drop-the-test.patch doesn't apply: "),
            "{problems:?}"
        );
    }

    #[test]
    fn a_patch_with_a_folded_from_line_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(dir.path(), fixture::HISTORY, |c| {
            let patch = c.join("history/shout/0001-Add-shout.patch");
            let text = std::fs::read_to_string(&patch).unwrap();
            let folded = text.replace(
                "From: Chen Wei <chen@example.com>",
                "From: Chen Wei\n <chen@example.com>",
            );
            std::fs::write(&patch, folded).unwrap();
        });
        assert_eq!(
            folded_from_problems(&c),
            [
                "history/shout/0001-Add-shout.patch: its From line is folded over several lines, which git doesn't read the same way every time: give the author a shorter name, so git format-patch writes it on one line"
            ]
        );
        let plain = tempfile::tempdir().unwrap();
        let c = greeter(plain.path(), fixture::HISTORY, |_| {});
        assert_eq!(folded_from_problems(&c), Vec::<String>::new());
    }

    /// A solution history: `main` as the starter has it, and `shout` rebased onto its tip.
    const REBASED: &str = "[[solution_history]]\nbranch = \"main\"\npatches = \"history/main\"\n\n[[solution_history]]\nbranch = \"shout\"\nfrom = { branch = \"main\", patch = 3 }\npatches = \"solution/history/shout\"\ncheckout = true\n";

    #[test]
    fn a_solution_history_builds_the_solutions_repository() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(
            dir.path(),
            &format!("{}\n{REBASED}", fixture::HISTORY),
            |c| {
                fixture::put(
                    c,
                    "solution/history/shout/0001-Add-shout.patch",
                    fixture::PATCHES[3].1,
                );
                fixture::put(c, "solution/README.md", "# greeter\n\nSays hello.\n");
            },
        );
        let ws = dir.path().join("work");
        assert_eq!(solution_workspace(&c, &ws).unwrap(), Vec::<String>::new());
        let git = |args: &[&str]| fixture::git(&ws, args);
        assert_eq!(git(&["rev-parse", "HEAD~1"]), fixture::MAIN);
        assert_eq!(git(&["status", "--porcelain", "--untracked-files=all"]), "");
        assert!(ws.join("tests/stretch1.rs").exists());
        assert!(!ws.join("history").exists());
        // The solution's patches aren't solution files, for the page or the tutor.
        assert!(
            c.solution_files()
                .iter()
                .all(|(p, _)| !p.starts_with("history/"))
        );
    }

    #[test]
    fn a_solution_history_whose_tip_differs_from_the_solution_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(
            dir.path(),
            &format!("{}\n{REBASED}", fixture::HISTORY),
            |c| {
                fixture::put(
                    c,
                    "solution/history/shout/0001-Add-shout.patch",
                    fixture::PATCHES[3].1,
                );
            },
        );
        let problems = solution_workspace(&c, &dir.path().join("work")).unwrap();
        assert_eq!(
            problems,
            [
                "the solution history's tip, branch shout, isn't the starter with the solution laid over it (the stage test files aside): README.md differs"
            ]
        );
    }

    #[test]
    fn without_a_solution_history_the_solution_lies_uncommitted_on_the_starters() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(dir.path(), fixture::HISTORY, |c| {
            fixture::put(c, "solution/src/lib.rs", "// solved\n");
        });
        let ws = dir.path().join("work");
        assert_eq!(solution_workspace(&c, &ws).unwrap(), Vec::<String>::new());
        let git = |args: &[&str]| fixture::git(&ws, args);
        assert_eq!(git(&["rev-parse", "HEAD"]), fixture::SHOUT);
        assert_eq!(git(&["status", "--porcelain"]), "M src/lib.rs");
    }

    #[test]
    fn a_challenge_without_a_history_gets_the_learners_starter_commit_in_verify_too() {
        let dir = tempfile::tempdir().unwrap();
        let c = greeter(dir.path(), "", |_| {});
        let ws = dir.path().join("work");
        assert_eq!(starter_repository_problems(&c, &ws), Vec::<String>::new());
        assert_eq!(fixture::git(&ws, &["log", "--format=%s"]), "Starter code");
        assert!(!ws.join("tests/stretch1.rs").exists());
        let ws = dir.path().join("solved");
        solution_workspace(&c, &ws).unwrap();
        assert_eq!(fixture::git(&ws, &["log", "--format=%s"]), "Starter code");
        assert!(ws.join("tests/stretch1.rs").exists());
    }
}
