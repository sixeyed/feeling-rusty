//! `rusty verify`: check that every challenge is well-formed and that its solution really works.

use crate::checks::{self, CheckEnv, Outcome};
use crate::content::{Challenge, CheckSpec, Content, Kind};
use crate::workspace::copy_tree;
use std::collections::BTreeSet;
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
        let has_test_check = s.checks.iter().any(|c| matches!(c, CheckSpec::Test));
        if has_test_check && s.test_names.is_empty() {
            problems.push(format!(
                "{}: starter/tests/{}.rs is missing or has no tests",
                s.id, s.id
            ));
        }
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
    problems
}

async fn dynamic_problems(c: &Challenge, env: &CheckEnv) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(core) = c.stages.first() else {
        return problems;
    };
    let work = match tempfile::tempdir() {
        Ok(d) => d,
        Err(e) => return vec![format!("could not create a temp dir: {e}")],
    };
    let dir = work.path().join(&c.id);
    let starter = c.starter_dir();

    // 1. The starter, with only the core tests, must not already pass.
    if let Err(e) = copy_tree(&starter, &dir, &|rel| {
        c.stage_of_test_file(rel).is_some_and(|s| s.id != core.id)
    }) {
        return vec![format!("could not copy the starter: {e:#}")];
    }
    let r = checks::run_stage(c, core, &dir, &starter, env).await;
    if r.status == Outcome::Passed {
        problems.push("the starter already passes the core stage".into());
    }
    let build_output: Vec<&str> = r
        .items
        .iter()
        .filter(|i| i.status == Outcome::BuildError)
        .map(|i| i.output.as_str())
        .collect();
    problems.extend(starter_core_problem(
        c.kind,
        r.status,
        &build_output.join("\n"),
        &c.learner_adds,
    ));

    // 2. With the solution laid over the full starter, every stage must pass.
    let _ = std::fs::remove_dir_all(&dir);
    let overlay = copy_tree(&starter, &dir, &|_| false)
        .and_then(|()| copy_tree(&c.solution_dir(), &dir, &|_| false));
    if let Err(e) = overlay {
        return vec![format!("could not overlay the solution: {e:#}")];
    }
    for stage in &c.stages {
        let r = checks::run_stage(c, stage, &dir, &starter, env).await;
        if r.status != Outcome::Passed {
            for item in r.items.iter().filter(|i| i.status != Outcome::Passed) {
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
    for (label, args) in [
        (
            "clippy",
            vec!["clippy", "--all-targets", "--", "-D", "warnings"],
        ),
        ("rustfmt", vec!["fmt", "--check"]),
    ] {
        let out = tokio::process::Command::new("cargo")
            .args(&args)
            .current_dir(&dir)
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

/// The crate a compiler error says is missing, if it is that kind of error: rustc names it
/// as an "unresolved module or unlinked crate" for `use chrono::...` and `chrono::...`, and
/// as not "in the list of imported crates" for `::chrono::...`.
fn missing_crate_named(line: &str) -> Option<&str> {
    [
        ("unresolved module or unlinked crate `", "`"),
        ("could not find `", "` in the list of imported crates"),
    ]
    .into_iter()
    .find_map(|(before, after)| {
        let rest = &line[line.find(before)? + before.len()..];
        Some(&rest[..rest.find(after)?])
    })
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

    let mut explained = 0;
    let mut others = Vec::new();
    for lines in &errors {
        let header = lines[0];
        let unresolved = header.starts_with("error[E0432]") || header.starts_with("error[E0433]");
        match lines.iter().find_map(|l| missing_crate_named(l)) {
            Some(name) if unresolved && learner_adds.iter().any(|c| c == name) => explained += 1,
            Some(name) if unresolved => {
                others.push(format!(
                    "`{name}` is missing too, and learner_adds doesn't list it"
                ));
            }
            _ => others.push(format!("`{header}`")),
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

/// Returns true when everything is fine.
pub async fn run(content: &Content, data_dir: &Path, opts: Options) -> bool {
    let env = CheckEnv {
        target_dir: data_dir.join("verify-target"),
        scratch_dir: data_dir.join("verify-scratch"),
    };
    let mut ok = true;
    if opts.only.is_none() {
        for e in &content.load_errors {
            println!("FAIL  {e}");
            ok = false;
        }
    }
    let mut checked = 0;
    for c in &content.challenges {
        if opts.only.as_ref().is_some_and(|o| o != &c.id) {
            continue;
        }
        checked += 1;
        let mut problems = static_problems(c);
        for p in &c.prerequisites {
            if content.get(p).is_none() {
                problems.push(format!("unknown prerequisite {p}"));
            }
        }
        if problems.is_empty() && !opts.static_only {
            problems.extend(dynamic_problems(c, &env).await);
        }
        if problems.is_empty() {
            println!("ok    {}", c.id);
        } else {
            ok = false;
            println!("FAIL  {}", c.id);
            for p in problems {
                println!("        - {}", p.replace('\n', "\n          "));
            }
        }
    }
    println!("\n{checked} challenge(s) checked.");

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

#[cfg(test)]
mod tests {
    use super::*;

    // Real output from rustc 1.100 for `cargo test --test core --no-run`, as the runner tidies
    // it, on a crate whose `Cargo.toml` has no dependencies.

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

    fn chrono() -> Vec<String> {
        vec!["chrono".to_string()]
    }

    #[test]
    fn a_build_missing_only_listed_crates_is_accepted() {
        assert_eq!(only_missing_crates(ONLY_CHRONO, &chrono()), Ok(()));
        assert_eq!(only_missing_crates(ROOTED_CHRONO, &chrono()), Ok(()));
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
}
