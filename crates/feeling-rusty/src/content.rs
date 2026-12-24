//! Loading challenges from a content directory.

use crate::history::History;
use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Write,
    FixCompile,
    FixBug,
    Refactor,
    Extend,
    Issue,
    Capstone,
}

/// One check a stage must pass.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum CheckSpec {
    /// `cargo test --test <target>`, with `--features` when `features` lists any and
    /// `--no-default-features` with `no_default_features`. The target defaults to the stage id.
    Test {
        #[serde(default)]
        target: Option<String>,
        #[serde(default)]
        features: Vec<String>,
        #[serde(default)]
        no_default_features: bool,
    },
    /// `cargo clippy --all-targets -- -D warnings`
    Clippy,
    /// `cargo fmt --check`
    Fmt,
    /// `cargo test --doc`: the doc tests must pass, and there must be at least one.
    Doctest,
    /// `cargo test --lib`: the tests in the library (`src/lib.rs` or its modules) must pass, and there must be at least one.
    Unit,
    /// The learner's `tests/<test>.rs` must fail on the pristine starter and pass on their code.
    Regression { test: String },
    /// A file in the workspace must contain the expected answer.
    Answer { file: String, expect: String },
    /// A source file must use every construct in `needs` and none in `forbids` (comments don't count).
    Source {
        file: String,
        #[serde(default)]
        needs: Vec<String>,
        #[serde(default)]
        forbids: Vec<String>,
        message: String,
    },
    /// `cargo +<pinned nightly> miri test --test <target>`: the same tests run under Miri, which
    /// stops at the first undefined behaviour. Skipped, never failed, when that toolchain or its
    /// Miri isn't installed or Miri can't build its standard library, so it can't decide a pass
    /// on its own. With `starter_fails`, verify
    /// also checks that it fails on the starter.
    Miri {
        #[serde(default)]
        target: Option<String>,
        #[serde(default)]
        features: Vec<String>,
        #[serde(default)]
        no_default_features: bool,
        #[serde(default)]
        starter_fails: bool,
    },
    /// `cargo deny --offline check <checks>` with the workspace's `deny.toml`. Skipped, never
    /// failed, where cargo-deny isn't installed, so it can't decide a pass on its own.
    Deny {
        #[serde(default = "default_deny_checks")]
        checks: Vec<String>,
    },
}

/// What a `deny` check may run: every check of cargo-deny's that works offline. `advisories`
/// needs the advisory database, which cargo-deny downloads.
pub const DENY_CHECKS: [&str; 3] = ["licenses", "bans", "sources"];

fn default_deny_checks() -> Vec<String> {
    DENY_CHECKS.map(String::from).to_vec()
}

impl CheckSpec {
    /// The check a stage gets when it lists none: its own tests, with the default features.
    pub fn default_test() -> CheckSpec {
        CheckSpec::Test {
            target: None,
            features: Vec::new(),
            no_default_features: false,
        }
    }

    /// The check's `kind`, as `challenge.toml` spells it.
    pub fn kind(&self) -> &'static str {
        match self {
            CheckSpec::Test { .. } => "test",
            CheckSpec::Clippy => "clippy",
            CheckSpec::Fmt => "fmt",
            CheckSpec::Doctest => "doctest",
            CheckSpec::Unit => "unit",
            CheckSpec::Regression { .. } => "regression",
            CheckSpec::Answer { .. } => "answer",
            CheckSpec::Source { .. } => "source",
            CheckSpec::Miri { .. } => "miri",
            CheckSpec::Deny { .. } => "deny",
        }
    }

    /// Does the check need a tool beyond cargo, rustc, clippy and rustfmt, so that it is skipped
    /// where that tool isn't installed? Such a check never decides a pass on its own.
    pub fn is_skippable(&self) -> bool {
        matches!(self, CheckSpec::Miri { .. } | CheckSpec::Deny { .. })
    }

    /// The test file a `test` or `miri` check runs, `tests/<target>.rs`, in a stage with this
    /// id; `None` for any other kind.
    pub fn test_target<'a>(&'a self, stage_id: &'a str) -> Option<&'a str> {
        match self {
            CheckSpec::Test { target, .. } | CheckSpec::Miri { target, .. } => {
                Some(target.as_deref().unwrap_or(stage_id))
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct StageToml {
    id: String,
    title: String,
    #[serde(default)]
    checks: Option<Vec<CheckSpec>>,
}

#[derive(Debug, Clone, Deserialize)]
struct ChallengeToml {
    id: String,
    title: String,
    level: u32,
    kind: Kind,
    summary: String,
    estimate_minutes: u32,
    #[serde(default)]
    topics: Vec<String>,
    #[serde(default)]
    prerequisites: Vec<String>,
    #[serde(default)]
    order: Option<u32>,
    #[serde(default)]
    learner_adds: Vec<String>,
    #[serde(default, rename = "stage")]
    stages: Vec<StageToml>,
    #[serde(default)]
    history: Vec<crate::history::BranchToml>,
    #[serde(default)]
    solution_history: Vec<crate::history::BranchToml>,
}

#[derive(Debug, Clone)]
pub struct Stage {
    pub id: String,
    pub title: String,
    pub checks: Vec<CheckSpec>,
    pub brief: String,
    pub hints: Vec<String>,
    pub walkthrough: String,
    /// Test names found in `starter/tests/<target>.rs` for each target of the stage's `test` and
    /// `miri` checks, so the runner can list them before a build works. A target with no file in
    /// the starter has no entry: it's a file the learner writes.
    pub test_names: BTreeMap<String, Vec<String>>,
}

impl Stage {
    /// The test files the stage's `test` and `miri` checks run, `tests/<target>.rs`, in check
    /// order.
    pub fn test_targets(&self) -> impl Iterator<Item = &str> {
        self.checks.iter().filter_map(|c| c.test_target(&self.id))
    }

    /// Is `tests/<target>.rs` a file the learner writes, rather than one the starter provides?
    pub fn learner_writes(&self, target: &str) -> bool {
        !self.test_names.contains_key(target)
    }
}

#[derive(Debug, Clone)]
pub struct Challenge {
    pub id: String,
    pub title: String,
    pub level: u32,
    pub kind: Kind,
    pub summary: String,
    pub estimate_minutes: u32,
    pub topics: Vec<String>,
    pub prerequisites: Vec<String>,
    pub order: u32,
    /// Crates the learner adds to `Cargo.toml` during the core stage, so the starter's
    /// core tests can't build until they do.
    pub learner_adds: Vec<String>,
    pub intro: String,
    pub stages: Vec<Stage>,
    pub dir: PathBuf,
    /// The git history the workspace starts with, from `[[history]]`.
    pub history: Option<History>,
    /// The history verify builds the solution's repository from, in place of `history`.
    pub solution_history: Option<History>,
}

impl Challenge {
    pub fn starter_dir(&self) -> PathBuf {
        self.dir.join("starter")
    }
    pub fn solution_dir(&self) -> PathBuf {
        self.dir.join("solution")
    }
    pub fn stage(&self, id: &str) -> Option<&Stage> {
        self.stages.iter().find(|s| s.id == id)
    }
    pub fn stage_index(&self, id: &str) -> Option<usize> {
        self.stages.iter().position(|s| s.id == id)
    }
    /// Is this path (relative to the starter) a test file of one of the stages: `tests/<stage id>.rs`,
    /// or a file one of its `test` checks names as its target?
    pub fn stage_of_test_file(&self, rel: &Path) -> Option<&Stage> {
        let mut parts = rel.components();
        let first = parts.next()?.as_os_str().to_str()?;
        let second = parts.next()?.as_os_str().to_str()?;
        if first != "tests" || parts.next().is_some() {
            return None;
        }
        let stem = second.strip_suffix(".rs")?;
        self.stage(stem).or_else(|| {
            self.stages
                .iter()
                .find(|s| s.test_targets().any(|t| t == stem))
        })
    }
    /// Text files of the reference solution, relative path + content, without the patches of
    /// a solution history.
    pub fn solution_files(&self) -> Vec<(String, String)> {
        read_text_tree(&self.solution_dir())
            .into_iter()
            .filter(|(path, _)| !self.is_solution_history_path(Path::new(path)))
            .collect()
    }
    /// Is this path (relative to the solution) part of the solution's history, `history/`, rather
    /// than a file of the solution? Only when the challenge has a `[[solution_history]]`.
    pub fn is_solution_history_path(&self, rel: &Path) -> bool {
        self.solution_history.is_some() && rel.starts_with("history")
    }
    /// The stage test files the starter provides, `tests/<name>.rs`, which the engine copies in as
    /// their stages unlock: every one, whichever stage it belongs to.
    pub fn stage_test_files(&self) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(self.starter_dir().join("tests")) else {
            return Vec::new();
        };
        let mut files: Vec<String> = entries
            .filter_map(std::result::Result::ok)
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter_map(|e| e.file_name().to_str().map(|n| format!("tests/{n}")))
            .filter(|rel| self.stage_of_test_file(Path::new(rel)).is_some())
            .collect();
        files.sort();
        files
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LevelInfo {
    pub level: u32,
    pub title: String,
    pub description: String,
    /// The level's content is finished. Levels that aren't ready are shown greyed out
    /// and can't be opened unless the app runs with `--all-levels`.
    #[serde(default)]
    pub ready: bool,
}

#[derive(Debug, Deserialize)]
struct LevelsToml {
    #[serde(default)]
    level: Vec<LevelInfo>,
}

#[derive(Debug, Deserialize)]
struct TopicsToml {
    #[serde(default)]
    topic: Vec<Topic>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Topic {
    pub id: String,
    pub level: u32,
    /// Readable name, shown in the challenge's Library section.
    #[serde(default)]
    pub title: Option<String>,
    /// Further reading for the topic.
    #[serde(default)]
    pub links: Vec<Link>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Link {
    pub title: String,
    pub url: String,
}

#[derive(Debug)]
pub struct Content {
    pub levels: Vec<LevelInfo>,
    pub challenges: Vec<Challenge>,
    pub topics: Vec<Topic>,
    /// Problems found while loading; `verify` reports them, `serve` logs them.
    pub load_errors: Vec<String>,
}

impl Content {
    pub fn load(root: &Path) -> Result<Content> {
        // Absolute, so every path made from a challenge's folder means the same in a process
        // that runs elsewhere: `git am` replays a history's patches from inside a repository.
        let root = &std::path::absolute(root)
            .with_context(|| format!("the content folder {}", root.display()))?;
        let mut challenges = Vec::new();
        let mut load_errors = Vec::new();
        for entry in walkdir::WalkDir::new(root)
            .min_depth(1)
            .max_depth(3)
            .sort_by_file_name()
        {
            let entry = entry?;
            if entry.file_name() == "challenge.toml" {
                let dir = entry.path().parent().unwrap().to_path_buf();
                match load_challenge(&dir) {
                    Ok(c) => challenges.push(c),
                    Err(e) => load_errors.push(format!("{}: {e:#}", dir.display())),
                }
            }
        }
        challenges.sort_by(|a, b| (a.level, a.order, &a.id).cmp(&(b.level, b.order, &b.id)));
        let mut seen = BTreeMap::new();
        for c in &challenges {
            if let Some(prev) = seen.insert(c.id.clone(), c.dir.clone()) {
                load_errors.push(format!(
                    "duplicate challenge id {} in {} and {}",
                    c.id,
                    prev.display(),
                    c.dir.display()
                ));
            }
        }
        let levels = match std::fs::read_to_string(root.join("levels.toml")) {
            Ok(text) => {
                toml::from_str::<LevelsToml>(&text)
                    .context("levels.toml")?
                    .level
            }
            Err(_) => Vec::new(),
        };
        let topics = match std::fs::read_to_string(root.join("coverage/topics.toml")) {
            Ok(text) => {
                toml::from_str::<TopicsToml>(&text)
                    .context("coverage/topics.toml")?
                    .topic
            }
            Err(_) => Vec::new(),
        };
        Ok(Content {
            levels,
            challenges,
            topics,
            load_errors,
        })
    }

    pub fn get(&self, id: &str) -> Option<&Challenge> {
        self.challenges.iter().find(|c| c.id == id)
    }

    pub fn level_info(&self, level: u32) -> LevelInfo {
        self.levels
            .iter()
            .find(|l| l.level == level)
            .cloned()
            .unwrap_or(LevelInfo {
                level,
                title: format!("Level {level}"),
                description: String::new(),
                ready: false,
            })
    }
}

fn load_challenge(dir: &Path) -> Result<Challenge> {
    let text = std::fs::read_to_string(dir.join("challenge.toml")).context("challenge.toml")?;
    let meta: ChallengeToml = toml::from_str(&text).context("challenge.toml")?;
    if meta.stages.is_empty() && meta.kind != Kind::Capstone {
        bail!("no stages");
    }
    let history = (!meta.history.is_empty())
        .then(|| History::load(dir, &meta.history, "[[history]]", &["history"]))
        .transpose()?;
    let solution_history = (!meta.solution_history.is_empty())
        .then(|| {
            History::load(
                dir,
                &meta.solution_history,
                "[[solution_history]]",
                &["history", "solution/history"],
            )
        })
        .transpose()?;
    if solution_history.is_some() && history.is_none() {
        bail!(
            "[[solution_history]] replaces the starter's [[history]] for verify, and there is no [[history]]"
        );
    }
    let brief = split_stages(&read_or_empty(&dir.join("brief.md")));
    let hints = split_stages(&read_or_empty(&dir.join("hints.md")));
    let walkthrough = split_stages(&read_or_empty(&dir.join("walkthrough.md")));
    let mut stages = Vec::new();
    for s in &meta.stages {
        let empty_source_check = s.checks.iter().flatten().find_map(|c| match c {
            CheckSpec::Source {
                needs,
                forbids,
                message,
                ..
            } if needs.is_empty() && forbids.is_empty() => Some(message),
            _ => None,
        });
        if let Some(message) = empty_source_check {
            bail!(
                "stage {}: the source check \"{message}\" has no needs or forbids",
                s.id
            );
        }
        for check in s.checks.iter().flatten() {
            if let CheckSpec::Deny { checks } = check
                && let Some(problem) = deny_checks_problem(checks)
            {
                bail!("stage {}: {problem}", s.id);
            }
        }
        let checks = s
            .checks
            .clone()
            .unwrap_or_else(|| vec![CheckSpec::default_test()]);
        let test_names = checks
            .iter()
            .filter_map(|c| c.test_target(&s.id))
            .filter_map(|target| {
                let file = dir.join("starter/tests").join(format!("{target}.rs"));
                let source = std::fs::read_to_string(file).ok()?;
                Some((target.to_string(), test_names_in(&source)))
            })
            .collect();
        let hint_text = hints.stages.get(&s.id).cloned().unwrap_or_default();
        stages.push(Stage {
            id: s.id.clone(),
            title: s.title.clone(),
            checks,
            brief: brief.stages.get(&s.id).cloned().unwrap_or_default(),
            hints: split_hints(&hint_text),
            walkthrough: walkthrough.stages.get(&s.id).cloned().unwrap_or_default(),
            test_names,
        });
    }
    Ok(Challenge {
        id: meta.id,
        title: meta.title,
        level: meta.level,
        kind: meta.kind,
        summary: meta.summary,
        estimate_minutes: meta.estimate_minutes,
        topics: meta.topics,
        prerequisites: meta.prerequisites,
        order: meta.order.unwrap_or(100),
        learner_adds: meta.learner_adds,
        intro: brief.intro,
        stages,
        dir: dir.to_path_buf(),
        history,
        solution_history,
    })
}

/// What's wrong with a `deny` check's `checks`, if anything: each must be one cargo-deny runs
/// offline, and there must be at least one.
fn deny_checks_problem(checks: &[String]) -> Option<String> {
    let runs = "licenses, bans and sources";
    if checks.is_empty() {
        return Some(format!(
            "a deny check's checks lists none: leave it out to run {runs}"
        ));
    }
    checks
        .iter()
        .find(|c| !DENY_CHECKS.contains(&c.as_str()))
        .map(|c| {
            if c == "advisories" {
                format!(
                    "a deny check can't run advisories: it needs the advisory database, which cargo-deny downloads and the runner never does. A deny check runs {runs}"
                )
            } else {
                format!("a deny check can't run {c}: it runs {runs}")
            }
        })
}

fn read_or_empty(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

struct Staged {
    intro: String,
    stages: BTreeMap<String, String>,
}

/// Split a markdown file on `<!-- stage: id -->` marker lines.
fn split_stages(text: &str) -> Staged {
    let marker = Regex::new(r"^\s*<!--\s*stage:\s*([A-Za-z0-9_-]+)\s*-->\s*$").unwrap();
    let mut intro = String::new();
    let mut stages: BTreeMap<String, String> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        if let Some(c) = marker.captures(line) {
            current = Some(c[1].to_string());
            stages.entry(c[1].to_string()).or_default();
            continue;
        }
        let target = match &current {
            Some(id) => stages.get_mut(id).unwrap(),
            None => &mut intro,
        };
        target.push_str(line);
        target.push('\n');
    }
    for v in stages.values_mut() {
        *v = v.trim().to_string();
    }
    Staged {
        intro: intro.trim().to_string(),
        stages,
    }
}

/// Hints within a stage are separated by a line containing only `---`.
fn split_hints(text: &str) -> Vec<String> {
    let mut hints = vec![String::new()];
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
        }
        if !in_code && line.trim() == "---" {
            hints.push(String::new());
            continue;
        }
        let last = hints.last_mut().unwrap();
        last.push_str(line);
        last.push('\n');
    }
    hints
        .into_iter()
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .collect()
}

/// Names of `#[test]` functions in a test file (best effort, textual).
pub fn test_names_in(source: &str) -> Vec<String> {
    let re = Regex::new(
        r"#\[(?:\w+::)*test(?:\([^\]]*\))?\]\s*(?:#\[[^\]]*\]\s*)*(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)",
    )
    .unwrap();
    re.captures_iter(source).map(|c| c[1].to_string()).collect()
}

/// All UTF-8 files under a directory as (relative path, content), sorted.
pub fn read_text_tree(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in walkdir::WalkDir::new(dir)
        .sort_by_file_name()
        .into_iter()
        .filter_map(std::result::Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry.path().strip_prefix(dir).unwrap();
        if crate::workspace::is_ignored_path(rel) {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(entry.path()) {
            out.push((rel.to_string_lossy().replace('\\', "/"), text));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_stage_markers_and_intro() {
        let s =
            split_stages("Intro\n\n<!-- stage: core -->\nDo it\n<!-- stage: stretch1 -->\nMore\n");
        assert_eq!(s.intro, "Intro");
        assert_eq!(s.stages["core"], "Do it");
        assert_eq!(s.stages["stretch1"], "More");
    }

    #[test]
    fn splits_hints_but_not_inside_code() {
        let h = split_hints("one\n---\ntwo\n```\n---\n```\n---\nthree");
        assert_eq!(h.len(), 3);
        assert!(h[1].contains("---"));
    }

    fn write_challenge(checks: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let toml = format!(
            "id = \"l3-x\"\ntitle = \"X\"\nlevel = 3\nkind = \"write\"\nsummary = \"s\"\nestimate_minutes = 5\n\n[[stage]]\nid = \"core\"\ntitle = \"Core\"\nchecks = [{checks}]\n"
        );
        std::fs::write(dir.path().join("challenge.toml"), toml).unwrap();
        dir
    }

    #[test]
    fn loads_a_source_check() {
        let dir = write_challenge(
            r#"{ kind = "source", file = "src/lib.rs", needs = ["HashSet"], message = "Store the guests in a HashSet" }"#,
        );
        let c = load_challenge(dir.path()).unwrap();
        assert!(matches!(
            &c.stages[0].checks[0],
            CheckSpec::Source { needs, forbids, .. } if needs == &["HashSet"] && forbids.is_empty()
        ));
    }

    #[test]
    fn rejects_a_source_check_with_nothing_to_look_for() {
        let dir = write_challenge(
            r#"{ kind = "source", file = "src/lib.rs", message = "Use something" }"#,
        );
        let err = load_challenge(dir.path()).unwrap_err();
        assert!(format!("{err:#}").contains("needs or forbids"), "{err:#}");
    }

    #[test]
    fn a_test_check_with_neither_key_is_what_it_was() {
        let dir = write_challenge(r#"{ kind = "test" }"#);
        let c = load_challenge(dir.path()).unwrap();
        let check = &c.stages[0].checks[0];
        assert!(matches!(
            check,
            CheckSpec::Test { target: None, features, no_default_features: false } if features.is_empty()
        ));
        assert_eq!(check.test_target("core"), Some("core"));
    }

    #[test]
    fn a_stage_with_no_checks_runs_its_own_tests() {
        let dir = write_challenge("");
        std::fs::write(
            dir.path().join("challenge.toml"),
            std::fs::read_to_string(dir.path().join("challenge.toml"))
                .unwrap()
                .replace("checks = []\n", ""),
        )
        .unwrap();
        let c = load_challenge(dir.path()).unwrap();
        assert_eq!(c.stages[0].test_targets().collect::<Vec<_>>(), ["core"]);
    }

    #[test]
    fn a_test_check_can_name_its_target_and_features() {
        let dir = write_challenge(
            r#"{ kind = "test" }, { kind = "test", target = "stretch2_serde", features = ["serde"] }"#,
        );
        let tests = dir.path().join("starter/tests");
        std::fs::create_dir_all(&tests).unwrap();
        std::fs::write(tests.join("core.rs"), "#[test]\nfn plain() {}").unwrap();
        std::fs::write(
            tests.join("stretch2_serde.rs"),
            "#[test]\nfn round_trips() {}",
        )
        .unwrap();
        let c = load_challenge(dir.path()).unwrap();
        let stage = &c.stages[0];
        assert!(matches!(
            &stage.checks[1],
            CheckSpec::Test { target: Some(t), features, no_default_features: false } if t == "stretch2_serde" && features == &["serde"]
        ));
        assert_eq!(
            stage.test_targets().collect::<Vec<_>>(),
            ["core", "stretch2_serde"]
        );
        assert_eq!(stage.test_names["core"], ["plain"]);
        assert_eq!(stage.test_names["stretch2_serde"], ["round_trips"]);
        assert!(!stage.learner_writes("stretch2_serde"));
        // The target file belongs to its stage, so it stays out of the workspace until then.
        assert_eq!(
            c.stage_of_test_file(Path::new("tests/stretch2_serde.rs"))
                .map(|s| s.id.as_str()),
            Some("core")
        );
        assert!(c.stage_of_test_file(Path::new("tests/other.rs")).is_none());
    }

    #[test]
    fn a_target_missing_from_the_starter_is_one_the_learner_writes() {
        let dir = write_challenge(r#"{ kind = "test" }, { kind = "test", target = "card_text" }"#);
        let tests = dir.path().join("starter/tests");
        std::fs::create_dir_all(&tests).unwrap();
        std::fs::write(tests.join("core.rs"), "#[test]\nfn plain() {}").unwrap();
        let c = load_challenge(dir.path()).unwrap();
        let stage = &c.stages[0];
        assert!(!stage.learner_writes("core"));
        assert!(stage.learner_writes("card_text"));
        assert!(!stage.test_names.contains_key("card_text"));
        assert_eq!(
            c.stage_of_test_file(Path::new("tests/card_text.rs"))
                .map(|s| s.id.as_str()),
            Some("core")
        );
    }

    #[test]
    fn a_miri_check_takes_the_keys_a_test_check_does_and_its_file_belongs_to_the_stage() {
        let dir = write_challenge(
            r#"{ kind = "test" }, { kind = "miri" }, { kind = "miri", target = "core_ub", features = ["x"], starter_fails = true }"#,
        );
        let tests = dir.path().join("starter/tests");
        std::fs::create_dir_all(&tests).unwrap();
        std::fs::write(tests.join("core.rs"), "#[test]\nfn plain() {}").unwrap();
        std::fs::write(tests.join("core_ub.rs"), "#[test]\nfn reads() {}").unwrap();
        let c = load_challenge(dir.path()).unwrap();
        let stage = &c.stages[0];
        assert!(matches!(
            &stage.checks[1],
            CheckSpec::Miri { target: None, features, no_default_features: false, starter_fails: false } if features.is_empty()
        ));
        assert!(matches!(
            &stage.checks[2],
            CheckSpec::Miri { target: Some(t), features, no_default_features: false, starter_fails: true } if t == "core_ub" && features == &["x"]
        ));
        assert_eq!(
            stage.test_targets().collect::<Vec<_>>(),
            ["core", "core", "core_ub"]
        );
        assert_eq!(stage.test_names["core_ub"], ["reads"]);
        assert_eq!(
            c.stage_of_test_file(Path::new("tests/core_ub.rs"))
                .map(|s| s.id.as_str()),
            Some("core")
        );
    }

    #[test]
    fn a_deny_check_runs_licenses_bans_and_sources_unless_it_names_some() {
        let dir = write_challenge(
            r#"{ kind = "test" }, { kind = "deny" }, { kind = "deny", checks = ["bans"] }"#,
        );
        let c = load_challenge(dir.path()).unwrap();
        let stage = &c.stages[0];
        assert!(matches!(
            &stage.checks[1],
            CheckSpec::Deny { checks } if checks == &["licenses", "bans", "sources"]
        ));
        assert!(matches!(
            &stage.checks[2],
            CheckSpec::Deny { checks } if checks == &["bans"]
        ));
        // A deny check runs no test file.
        assert_eq!(stage.test_targets().collect::<Vec<_>>(), ["core"]);
        assert!(stage.checks[1].is_skippable());
        assert!(!stage.checks[0].is_skippable());
    }

    #[test]
    fn a_deny_check_that_names_advisories_or_nothing_known_is_rejected() {
        for (checks, expected) in [
            (
                r#"["licenses", "advisories"]"#,
                "stage core: a deny check can't run advisories: it needs the advisory database, which cargo-deny downloads and the runner never does. A deny check runs licenses, bans and sources",
            ),
            (
                r#"["licences"]"#,
                "stage core: a deny check can't run licences: it runs licenses, bans and sources",
            ),
            (
                "[]",
                "stage core: a deny check's checks lists none: leave it out to run licenses, bans and sources",
            ),
        ] {
            let dir = write_challenge(&format!(r#"{{ kind = "deny", checks = {checks} }}"#));
            let err = format!("{:#}", load_challenge(dir.path()).unwrap_err());
            assert!(err.contains(expected), "{checks}\n=> {err}");
        }
    }

    #[test]
    fn a_test_or_miri_check_can_turn_the_default_features_off() {
        let dir = write_challenge(
            r#"{ kind = "test", no_default_features = true, features = ["x"] }, { kind = "miri", no_default_features = true }, { kind = "test" }"#,
        );
        let c = load_challenge(dir.path()).unwrap();
        let checks = &c.stages[0].checks;
        assert!(matches!(
            &checks[0],
            CheckSpec::Test { no_default_features: true, features, .. } if features == &["x"]
        ));
        assert!(matches!(
            &checks[1],
            CheckSpec::Miri {
                no_default_features: true,
                ..
            }
        ));
        assert!(matches!(
            &checks[2],
            CheckSpec::Test {
                no_default_features: false,
                ..
            }
        ));
    }

    /// The fixture challenge with `history` in place of its history tables: the load error.
    fn history_error(history: &str) -> String {
        let dir = tempfile::tempdir().unwrap();
        let c = crate::history::fixture::write(dir.path(), history);
        format!("{:#}", load_challenge(&c).unwrap_err())
    }

    const MAIN: &str = "[[history]]\nbranch = \"main\"\npatches = \"history/main\"\n";
    const SHOUT: &str = "[[history]]\nbranch = \"shout\"\nfrom = { branch = \"main\", patch = 2 }\npatches = \"history/shout\"\n";

    #[test]
    fn a_history_loads_its_branches_patches_and_tags() {
        let dir = tempfile::tempdir().unwrap();
        let c = crate::history::fixture::write(dir.path(), crate::history::fixture::HISTORY);
        let c = load_challenge(&c).unwrap();
        let h = c.history.as_ref().unwrap();
        assert_eq!(h.checkout, "shout");
        assert_eq!(h.branches[0].patches.len(), 3);
        assert_eq!(h.branches[0].tags["v0.1.0"], 2);
        assert_eq!(h.branches[1].from, Some(("main".to_string(), 2)));
        assert!(c.solution_history.is_none());
        assert_eq!(c.stage_test_files(), ["tests/core.rs", "tests/stretch1.rs"]);
    }

    #[test]
    fn a_malformed_history_is_rejected() {
        let cases = [
            (format!("{MAIN}{SHOUT}"), "no branch has checkout = true"),
            (
                format!("{MAIN}checkout = true\n{SHOUT}checkout = true\n"),
                "main, shout all have checkout = true",
            ),
            (
                format!("{MAIN}{}", SHOUT.replace("branch = \"main\"", "branch = \"trunk\"")),
                "forks from trunk, which isn't a branch listed before it",
            ),
            (
                format!("{MAIN}{}checkout = true\n", SHOUT.replace("patch = 2", "patch = 4")),
                "forks from main's patch 4, but main has patches 1 to 3",
            ),
            (
                format!("{MAIN}tags = {{ \"v1\" = 9 }}\ncheckout = true\n"),
                "the tag v1 points at main's patch 9, but main has 3 patches",
            ),
            (
                format!("{SHOUT}checkout = true\n"),
                "the first branch, shout, is where the history starts",
            ),
            (
                format!("{MAIN}checkout = true\n[[history]]\nbranch = \"x\"\npatches = \"history/shout\"\n"),
                "branch x needs a from",
            ),
            (
                "[[history]]\nbranch = \"main\"\npatches = \"starter/src\"\ncheckout = true\n".to_string(),
                "must be a folder under history/",
            ),
            (
                "[[history]]\nbranch = \"main\"\npatches = \"history/../starter\"\ncheckout = true\n".to_string(),
                "must be a folder under history/",
            ),
            (
                format!("{MAIN}checkout = true\npatch = \"history/main\"\n"),
                "unknown field `patch`",
            ),
            (
                "[[history]]\nbranch = \"-x\"\npatches = \"history/main\"\ncheckout = true\n".to_string(),
                "the branch name \"-x\" isn't one this app accepts",
            ),
            (
                format!("{MAIN}checkout = true\n[[solution_history]]\nbranch = \"main\"\npatches = \"starter\"\ncheckout = true\n"),
                "must be a folder under history/ or solution/history/",
            ),
            (
                "[[solution_history]]\nbranch = \"main\"\npatches = \"history/main\"\ncheckout = true\n".to_string(),
                "there is no [[history]]",
            ),
        ];
        for (history, expected) in cases {
            let err = history_error(&history);
            assert!(err.contains(expected), "{history}\n=> {err}");
        }
    }

    #[test]
    fn a_history_folder_holds_numbered_patches_only() {
        let dir = tempfile::tempdir().unwrap();
        let c = crate::history::fixture::write(dir.path(), &format!("{MAIN}checkout = true\n"));
        std::fs::write(c.join("history/main/notes.md"), "").unwrap();
        let err = format!("{:#}", load_challenge(&c).unwrap_err());
        assert!(err.contains("history/main/notes.md isn't a patch"), "{err}");
        std::fs::remove_file(c.join("history/main/notes.md")).unwrap();
        std::fs::remove_file(c.join("history/main/0002-Punctuate-the-greeting-4.patch")).unwrap();
        let err = format!("{:#}", load_challenge(&c).unwrap_err());
        assert!(err.contains("history/main has no patch 0002"), "{err}");
    }

    #[test]
    fn finds_test_names() {
        let src = "#[test]\nfn a_b() {}\n#[tokio::test(start_paused = true)]\nasync fn c() {}\n#[test]\n#[should_panic]\nfn d() {}";
        assert_eq!(test_names_in(src), vec!["a_b", "c", "d"]);
    }
}
