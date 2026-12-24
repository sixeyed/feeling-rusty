//! Shared application state, the check loop, and the file watcher.

use crate::checks::{self, CheckEnv, CheckResult, Outcome};
use crate::content::{Challenge, Content};
use crate::progress::{ProgressStore, StageState};
use crate::workspace;
use anyhow::Result;
use chrono::Utc;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub enum Event {
    Check(CheckResult),
    Files(Vec<String>),
    Progress,
}

/// Per-challenge live state: the event channel and what is currently running.
pub struct Hub {
    pub tx: broadcast::Sender<Event>,
    pub last_check: Mutex<Option<CheckResult>>,
    pending: AtomicBool,
    running: AtomicBool,
    pub tutor_busy: AtomicBool,
}

pub struct Config {
    pub workspace_root: PathBuf,
    pub data_dir: PathBuf,
    pub tutor_model: String,
    /// Open every level, including ones whose content isn't finished.
    pub all_levels: bool,
    /// The hosts and origins the API answers to.
    pub hosts: crate::access::HostPolicy,
}

pub struct ToolInfo {
    pub available: bool,
    pub detail: Option<String>,
}

pub struct App {
    pub content: Content,
    pub progress: Mutex<ProgressStore>,
    pub cfg: Config,
    pub env: CheckEnv,
    pub tutor: ToolInfo,
    pub cargo: ToolInfo,
    hubs: Mutex<HashMap<String, Arc<Hub>>>,
    seq: AtomicU64,
}

impl App {
    pub fn new(content: Content, cfg: Config, tutor: ToolInfo, cargo: ToolInfo) -> Result<App> {
        std::fs::create_dir_all(&cfg.workspace_root)?;
        std::fs::create_dir_all(&cfg.data_dir)?;
        let progress = ProgressStore::open(&cfg.data_dir.join("progress.json"));
        let env = CheckEnv::new(cfg.data_dir.join("target"), cfg.data_dir.join("scratch"));
        Ok(App {
            content,
            progress: Mutex::new(progress),
            cfg,
            env,
            tutor,
            cargo,
            hubs: Mutex::new(HashMap::new()),
            seq: AtomicU64::new(1),
        })
    }

    pub fn workspace(&self, id: &str) -> PathBuf {
        self.cfg.workspace_root.join(id)
    }

    pub fn hub(&self, id: &str) -> Arc<Hub> {
        let mut hubs = self.hubs.lock().unwrap();
        hubs.entry(id.to_string())
            .or_insert_with(|| {
                Arc::new(Hub {
                    tx: broadcast::channel(64).0,
                    last_check: Mutex::new(None),
                    pending: AtomicBool::new(false),
                    running: AtomicBool::new(false),
                    tutor_busy: AtomicBool::new(false),
                })
            })
            .clone()
    }

    /// Create the workspace and mark the challenge started. Safe to call again.
    pub fn start(&self, challenge: &Challenge) -> Result<()> {
        let ws = self.workspace(&challenge.id);
        let already = self.progress.lock().unwrap().get(&challenge.id).started();
        if already && ws.join("Cargo.toml").exists() {
            return Ok(());
        }
        let first = challenge.stages.first().map(|s| s.id.clone());
        let unlocked: Vec<String> = if already {
            // Workspace was deleted by hand: rebuild it with the stages reached so far.
            let p = self.progress.lock().unwrap().get(&challenge.id);
            challenge
                .stages
                .iter()
                .filter(|s| p.stage_state(&s.id) != StageState::Locked)
                .map(|s| s.id.clone())
                .collect()
        } else {
            first.iter().cloned().collect()
        };
        workspace::create(challenge, &ws, &unlocked)?;
        self.progress.lock().unwrap().update(&challenge.id, |p| {
            if p.started_at.is_none() {
                p.started_at = Some(Utc::now());
            }
            if let Some(first) = first {
                let e = p.stages.entry(first).or_default();
                if e.state == StageState::Locked {
                    e.state = StageState::Active;
                }
            }
        });
        Ok(())
    }

    pub fn reset(&self, challenge: &Challenge) -> Result<()> {
        let ws = self.workspace(&challenge.id);
        if ws.exists() {
            std::fs::remove_dir_all(&ws)?;
        }
        self.progress.lock().unwrap().remove(&challenge.id);
        *self.hub(&challenge.id).last_check.lock().unwrap() = None;
        self.start(challenge)
    }

    /// Finish a stage (passed or revealed), unlock the next one, tell the page.
    pub fn finish_stage(&self, challenge: &Challenge, stage: &str, state: StageState) {
        let unlocked = self
            .progress
            .lock()
            .unwrap()
            .update(&challenge.id, |p| p.finish_stage(challenge, stage, state));
        if let Some(next) = unlocked
            && let Err(e) =
                workspace::unlock_stage(challenge, &self.workspace(&challenge.id), &next)
        {
            eprintln!("warning: could not unlock {next}: {e:#}");
        }
        let _ = self.hub(&challenge.id).tx.send(Event::Progress);
    }
}

/// Ask for a check run. Requests arriving while one is running collapse into one follow-up run.
pub fn request_check(app: &Arc<App>, id: &str) {
    let hub = app.hub(id);
    hub.pending.store(true, Ordering::SeqCst);
    if hub.running.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    let id = id.to_string();
    tokio::spawn(async move {
        loop {
            // Let a burst of saves settle.
            tokio::time::sleep(Duration::from_millis(250)).await;
            hub.pending.store(false, Ordering::SeqCst);
            run_check(&app, &id, &hub).await;
            if hub.pending.load(Ordering::SeqCst) {
                continue;
            }
            hub.running.store(false, Ordering::SeqCst);
            // A request may have slipped in between the two lines above.
            if hub.pending.load(Ordering::SeqCst) && !hub.running.swap(true, Ordering::SeqCst) {
                continue;
            }
            break;
        }
    });
}

async fn run_check(app: &Arc<App>, id: &str, hub: &Arc<Hub>) {
    let Some(challenge) = app.content.get(id) else {
        return;
    };
    let progress = app.progress.lock().unwrap().get(id);
    let ws = app.workspace(id);
    if !progress.started() || !ws.exists() {
        return;
    }
    let seq = app.seq.fetch_add(1, Ordering::SeqCst);
    let started_at = Utc::now();
    let clock = Instant::now();
    let mut result = CheckResult {
        seq,
        status: Outcome::Running,
        started_at,
        duration_ms: None,
        stages: Vec::new(),
    };
    let _ = hub.tx.send(Event::Check(result.clone()));

    // Every check, from the API or the watcher, comes through here: the unlocked stages' test
    // files go back first if the learner (or `git clean -fdx`) removed them. Putting one back is
    // a file event, so the watcher asks for one more check, which finds nothing to restore.
    let unlocked: Vec<String> = challenge
        .stages
        .iter()
        .filter(|s| progress.stage_state(&s.id) != StageState::Locked)
        .map(|s| s.id.clone())
        .collect();
    if let Err(e) = workspace::restore_test_files(challenge, &ws, &unlocked) {
        eprintln!("warning: could not put back {id}'s test files: {e:#}");
    }

    let starter = challenge.starter_dir();
    for stage in &challenge.stages {
        if progress.stage_state(&stage.id) == StageState::Locked {
            continue;
        }
        let r = checks::run_stage(challenge, stage, &ws, &starter, &app.env).await;
        result.stages.push(r);
    }
    result.status = checks::overall(&result.stages);
    result.duration_ms = Some(u64::try_from(clock.elapsed().as_millis()).unwrap_or(u64::MAX));
    *hub.last_check.lock().unwrap() = Some(result.clone());
    let _ = hub.tx.send(Event::Check(result.clone()));

    // Did the stage they're working on just pass?
    if let Some(active) = progress.active_stage(challenge) {
        let passed = result
            .stages
            .iter()
            .any(|s| s.stage == active && s.status == Outcome::Passed);
        if passed {
            app.finish_stage(challenge, active, StageState::Passed);
            // Run again so the newly unlocked stage's tests show up.
            hub.pending.store(true, Ordering::SeqCst);
        }
    }
}

/// Watch the workspace root; on change, tell the page and re-run that challenge's checks.
pub fn spawn_watcher(app: Arc<App>) -> Result<()> {
    use notify::{RecursiveMode, Watcher};
    let root = app.cfg.workspace_root.clone();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<PathBuf>();
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if let Ok(event) = res {
            if matches!(event.kind, notify::EventKind::Access(_)) {
                return;
            }
            for path in event.paths {
                let _ = tx.send(path);
            }
        }
    })?;
    watcher.watch(&root, RecursiveMode::Recursive)?;
    tokio::spawn(async move {
        let _keep_alive = watcher;
        loop {
            let Some(first) = rx.recv().await else { break };
            let mut batch = vec![first];
            // Gather everything that arrives in the next moment into one batch.
            let deadline = tokio::time::sleep(Duration::from_millis(150));
            tokio::pin!(deadline);
            loop {
                tokio::select! {
                    () = &mut deadline => break,
                    more = rx.recv() => match more {
                        Some(p) => batch.push(p),
                        None => break,
                    }
                }
            }
            let mut by_challenge: HashMap<String, BTreeSet<String>> = HashMap::new();
            for path in batch {
                if let Some((id, rel)) = split_workspace_path(&root, &path) {
                    by_challenge.entry(id).or_default().insert(rel);
                }
            }
            for (id, paths) in by_challenge {
                if app.content.get(&id).is_none() {
                    continue;
                }
                let _ = app
                    .hub(&id)
                    .tx
                    .send(Event::Files(paths.into_iter().collect()));
                request_check(&app, &id);
            }
        }
    });
    Ok(())
}

/// `<root>/<challenge id>/<rel>` → (id, rel), skipping build output and git internals.
fn split_workspace_path(root: &Path, path: &Path) -> Option<(String, String)> {
    let rel = path.strip_prefix(root).ok()?;
    let mut parts = rel.components();
    let id = parts.next()?.as_os_str().to_str()?.to_string();
    let rest = parts.as_path();
    if rest.as_os_str().is_empty() || workspace::is_ignored_path(rest) {
        return None;
    }
    Some((id, rest.to_string_lossy().replace('\\', "/")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::fixture;

    /// An app over the fixture challenge with a history; the challenge isn't started.
    fn app(dir: &Path) -> App {
        app_with(dir, fixture::HISTORY)
    }

    /// An app over the fixture challenge with `history` as its history tables (`""` for none).
    fn app_with(dir: &Path, history: &str) -> App {
        fixture::write(&dir.join("content"), history);
        let content = Content::load(&dir.join("content")).unwrap();
        assert!(content.load_errors.is_empty(), "{:?}", content.load_errors);
        let cfg = Config {
            workspace_root: dir.join("ws"),
            data_dir: dir.join("data"),
            tutor_model: "sonnet".into(),
            all_levels: true,
            hosts: crate::access::HostPolicy::new("127.0.0.1".parse().unwrap(), &[]).unwrap(),
        };
        let off = || ToolInfo {
            available: false,
            detail: None,
        };
        App::new(content, cfg, off(), off()).unwrap()
    }

    #[test]
    fn a_reset_rebuilds_the_history() {
        let dir = tempfile::tempdir().unwrap();
        let app = app(dir.path());
        let c = app.content.get("l11-greeter").unwrap();
        app.start(c).unwrap();
        let ws = app.workspace(&c.id);
        let git = |args: &[&str]| fixture::git(&ws, args);
        assert_eq!(git(&["rev-parse", "HEAD"]), fixture::SHOUT);
        // The learner's work: a commit, a rebase of the branch onto main, an edit and a new tag.
        std::fs::write(ws.join("src/lib.rs"), "// mine\n").unwrap();
        git(&[
            "-c",
            "user.name=L",
            "-c",
            "user.email=l@x",
            "commit",
            "-qam",
            "Mine",
        ]);
        git(&[
            "-c",
            "user.name=L",
            "-c",
            "user.email=l@x",
            "rebase",
            "-q",
            "main",
        ]);
        git(&["tag", "mine"]);
        std::fs::write(ws.join("README.md"), "changed\n").unwrap();
        assert_ne!(git(&["rev-parse", "HEAD"]), fixture::SHOUT);
        app.reset(c).unwrap();
        assert_eq!(git(&["rev-parse", "HEAD"]), fixture::SHOUT);
        assert_eq!(git(&["rev-parse", "main"]), fixture::MAIN);
        assert_eq!(git(&["tag", "--list"]), "v0.1.0");
        assert_eq!(git(&["rev-list", "--all", "--count"]), "4");
        assert_eq!(git(&["status", "--porcelain", "--untracked-files=all"]), "");
        assert!(ws.join("tests/core.rs").exists());
        assert!(!ws.join("tests/stretch1.rs").exists());
    }

    #[test]
    fn a_started_workspace_is_never_replayed_over() {
        let dir = tempfile::tempdir().unwrap();
        let app = app(dir.path());
        let c = app.content.get("l11-greeter").unwrap();
        app.start(c).unwrap();
        let ws = app.workspace(&c.id);
        let git = |args: &[&str]| fixture::git(&ws, args);
        std::fs::write(ws.join("src/lib.rs"), "// mine\n").unwrap();
        git(&[
            "-c",
            "user.name=L",
            "-c",
            "user.email=l@x",
            "commit",
            "-qam",
            "Mine",
        ]);
        let mine = git(&["rev-parse", "HEAD"]);
        app.start(c).unwrap();
        assert_eq!(git(&["rev-parse", "HEAD"]), mine);
        assert_eq!(
            std::fs::read_to_string(ws.join("src/lib.rs")).unwrap(),
            "// mine\n"
        );
    }

    /// Start the fixture challenge with `stages` unlocked, run a check and return the app, the
    /// workspace and each stage's outcome.
    async fn checked(
        dir: &Path,
        history: &str,
        stages: &[&str],
    ) -> (Arc<App>, PathBuf, Vec<(String, Outcome)>) {
        let app = Arc::new(app_with(dir, history));
        let c = app.content.get("l11-greeter").unwrap();
        app.start(c).unwrap();
        for s in stages.iter().skip(1) {
            app.progress.lock().unwrap().update(&c.id, |p| {
                p.stages.entry((*s).to_string()).or_default().state = StageState::Active;
            });
            workspace::unlock_stage(c, &app.workspace(&c.id), s).unwrap();
        }
        let ws = app.workspace(&c.id);
        let outcomes = check(&app).await;
        (app, ws, outcomes)
    }

    async fn check(app: &Arc<App>) -> Vec<(String, Outcome)> {
        let hub = app.hub("l11-greeter");
        run_check(app, "l11-greeter", &hub).await;
        let result = hub.last_check.lock().unwrap().clone().unwrap();
        result
            .stages
            .iter()
            .map(|s| (s.stage.clone(), s.status))
            .collect()
    }

    #[tokio::test]
    async fn a_check_puts_back_the_unlocked_stages_missing_test_files() {
        let dir = tempfile::tempdir().unwrap();
        let (app, ws, before) = checked(dir.path(), "", &["core", "stretch1"]).await;
        assert_eq!(before.len(), 2, "{before:?}");
        for f in ["tests/core.rs", "tests/stretch1.rs"] {
            std::fs::remove_file(ws.join(f)).unwrap();
        }
        assert_eq!(check(&app).await, before);
        assert!(ws.join("tests/core.rs").exists());
        assert!(ws.join("tests/stretch1.rs").exists());
    }

    #[tokio::test]
    async fn a_check_never_makes_a_locked_stages_test_file_or_overwrites_one() {
        let dir = tempfile::tempdir().unwrap();
        let app = Arc::new(app_with(dir.path(), ""));
        let c = app.content.get("l11-greeter").unwrap();
        app.start(c).unwrap();
        let ws = app.workspace(&c.id);
        // The learner's own edit to the core's tests, which fails, so stretch1 stays locked.
        let mine = "#[test]\nfn core() {\n    panic!(\"mine\");\n}\n";
        std::fs::write(ws.join("tests/core.rs"), mine).unwrap();
        assert_eq!(check(&app).await, [("core".to_string(), Outcome::Failed)]);
        assert_eq!(
            std::fs::read_to_string(ws.join("tests/core.rs")).unwrap(),
            mine
        );
        assert!(!ws.join("tests/stretch1.rs").exists());
    }

    #[tokio::test]
    async fn a_history_workspace_checks_as_before_after_git_clean() {
        let dir = tempfile::tempdir().unwrap();
        let (app, ws, before) = checked(dir.path(), fixture::HISTORY, &["core", "stretch1"]).await;
        let git = |args: &[&str]| fixture::git(&ws, args);
        let cleaned = git(&["clean", "-fdx"]);
        assert!(cleaned.contains("Removing tests/"), "{cleaned}");
        assert!(!ws.join("tests/core.rs").exists());
        assert!(ws.join(".git/info/exclude").exists());
        assert_eq!(check(&app).await, before);
        assert!(ws.join("tests/stretch1.rs").exists());
        assert_eq!(git(&["status", "--porcelain", "--untracked-files=all"]), "");
    }
}
