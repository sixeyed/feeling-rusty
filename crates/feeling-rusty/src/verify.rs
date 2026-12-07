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
    match (c.kind, r.status) {
        (Kind::FixCompile, Outcome::Failed) => {
            problems.push("kind is fix-compile but the starter compiles".into());
        }
        (Kind::Write | Kind::FixBug | Kind::Issue, Outcome::BuildError) => problems.push(format!(
            "kind is {:?} but the starter doesn't compile with the core tests",
            c.kind
        )),
        _ => {}
    }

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
