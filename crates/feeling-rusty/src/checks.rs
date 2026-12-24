//! Running a stage's checks against a cargo project and turning the output into results.

use crate::content::{Challenge, CheckSpec, Stage};
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Running,
    Passed,
    Failed,
    BuildError,
    /// A check that couldn't run here: a `miri` check where the pinned nightly or its Miri isn't
    /// installed, or a `deny` check where cargo-deny isn't. It neither fails a stage nor passes
    /// one alone.
    Skipped,
}

#[derive(Debug, Clone, Serialize)]
pub struct TestResult {
    pub name: String,
    /// "passed" | "failed" | "ignored" | "not-run"
    pub status: &'static str,
    pub output: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckItem {
    pub kind: &'static str,
    pub title: String,
    pub status: Outcome,
    pub tests: Vec<TestResult>,
    pub output: String,
    /// Didn't run because a check before it failed: a `clippy` or `miri` check waiting on the
    /// others. Only verify reads it; the API doesn't carry it.
    #[serde(skip)]
    pub waiting: bool,
}

impl CheckItem {
    /// A check that didn't run because a check before it failed.
    pub fn waiting(kind: &'static str, title: String) -> Self {
        Self {
            kind,
            title,
            status: Outcome::Failed,
            tests: Vec::new(),
            output: WAITS_FOR_EARLIER.into(),
            waiting: true,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StageResult {
    pub stage: String,
    pub status: Outcome,
    pub items: Vec<CheckItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckResult {
    pub seq: u64,
    pub status: Outcome,
    pub started_at: DateTime<Utc>,
    pub duration_ms: Option<u64>,
    pub stages: Vec<StageResult>,
}

/// Where and how to run cargo.
#[derive(Debug, Clone)]
pub struct CheckEnv {
    /// Shared cargo target directory, so dependencies are built once across challenges.
    pub target_dir: PathBuf,
    /// Scratch space for baseline copies (regression checks).
    pub scratch_dir: PathBuf,
    /// How long the learner's tests may run once they are built.
    pub test_timeout: Duration,
    /// The toolchain `miri` checks run with: the nightly pinned in the repo's `miri-toolchain`.
    pub miri_toolchain: String,
    /// How long the tests may run under Miri, which is many times slower than a normal run.
    pub miri_timeout: Duration,
    /// The cargo subcommand `deny` checks run, `deny`: only tests change it, to one that isn't
    /// installed.
    pub deny_subcommand: String,
    /// Variables set for every cargo run on top of the engine's own environment: none, except in
    /// tests that need cargo to see another home or no network.
    pub cargo_env: Vec<(String, String)>,
}

impl CheckEnv {
    pub fn new(target_dir: PathBuf, scratch_dir: PathBuf) -> CheckEnv {
        CheckEnv {
            target_dir,
            scratch_dir,
            test_timeout: TEST_TIMEOUT,
            miri_toolchain: pinned_miri_toolchain().to_string(),
            miri_timeout: MIRI_TIMEOUT,
            deny_subcommand: "deny".into(),
            cargo_env: Vec::new(),
        }
    }
}

/// The repo's `miri-toolchain` file, the one place the nightly for Miri is pinned. The Dockerfile,
/// CI and `scripts/check.sh` read the same file.
const MIRI_PIN: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../miri-toolchain"));

/// The nightly the `miri` check uses, such as `nightly-2026-12-23`.
pub fn pinned_miri_toolchain() -> &'static str {
    first_setting(MIRI_PIN)
}

/// The repo's `cargo-deny-release` file, the one place the cargo-deny release is pinned. The
/// Dockerfile and CI install that release with `scripts/install-cargo-deny.sh`.
const CARGO_DENY_PIN: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../cargo-deny-release"
));

/// The cargo-deny release the `deny` check's install command names, such as `0.22.3`.
pub fn pinned_cargo_deny() -> &'static str {
    first_setting(CARGO_DENY_PIN)
}

/// The first line of a pin file that isn't blank or a `#` comment, trimmed.
fn first_setting(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .unwrap_or_default()
}

struct Ran {
    success: bool,
    timed_out: bool,
    stdout: String,
    stderr: String,
}

/// Building may download and compile dependencies; running the learner's tests should be quick.
const BUILD_TIMEOUT: Duration = Duration::from_secs(600);
const TEST_TIMEOUT: Duration = Duration::from_secs(30);
/// What a `clippy` or `miri` check says when it didn't run because a check before it failed.
const WAITS_FOR_EARLIER: &str = "Runs once the checks above pass.";

/// Miri interprets the code, and allocation-heavy tests take minutes under it: one that finishes
/// in milliseconds normally took 201 seconds in Level 10's probes. Tests are meant to be small
/// enough to take seconds, so this is only reached by a hang or by a test far too big for Miri.
const MIRI_TIMEOUT: Duration = Duration::from_secs(300);
/// Asking rustup whether Miri is installed takes well under a second.
const PROBE_TIMEOUT: Duration = Duration::from_secs(60);
/// How long to go on reading cargo's output once it has finished or been stopped. The pipes close
/// as soon as the last process writing to them is gone; only a stray process the learner's code
/// started in a group of its own can keep them open, and the check doesn't wait for that.
const DRAIN_LIMIT: Duration = Duration::from_secs(2);
/// How much of each of cargo's pipes is kept: the start and the end, so a test that writes in a
/// loop can't fill the engine's memory, and libtest's list of tests and its summary both survive.
const KEEP_HEAD: usize = 4 << 20;
const KEEP_TAIL: usize = 4 << 20;

async fn cargo(dir: &Path, env: &CheckEnv, args: &[&str], limit: Duration) -> Ran {
    cargo_on(None, dir, env, args, limit).await
}

/// `cargo`, with another toolchain than the default when `toolchain` names one.
async fn cargo_on(
    toolchain: Option<&str>,
    dir: &Path,
    env: &CheckEnv,
    args: &[&str],
    limit: Duration,
) -> Ran {
    let mut command = Command::new("cargo");
    // Every cargo a check runs (test, miri, regression, clippy, fmt) goes through here. Tests that
    // run git see the workspace's repository, never one that a GIT_DIR or GIT_INDEX_FILE the app
    // inherited points at.
    for key in crate::history::git_variables() {
        command.env_remove(key);
    }
    if let Some(toolchain) = toolchain {
        // rustup's cargo takes a leading `+toolchain` over rust-toolchain.toml and
        // RUSTUP_TOOLCHAIN, and passes the choice on to the cargo and rustc it runs. Without
        // auto-install, a toolchain that isn't there is an error, not a 500 MB download.
        // MIRIFLAGS goes for the reason RUSTFLAGS does: the same code gets the same verdict.
        command
            .arg(format!("+{toolchain}"))
            .env("RUSTUP_AUTO_INSTALL", "0")
            .env_remove("MIRIFLAGS");
    }
    command
        .args(args)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", &env.target_dir)
        .env("CARGO_TERM_COLOR", "never")
        .env_remove("RUSTFLAGS")
        .envs(env.cargo_env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    // A group of its own, so stopping it stops the test binary cargo started too. Out of the
    // engine's group, a terminal's signals no longer reach it: the engine's signal handlers
    // stop every live group instead (`exit_on`).
    #[cfg(unix)]
    command.process_group(0);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            return Ran {
                success: false,
                timed_out: false,
                stdout: String::new(),
                stderr: format!("could not run cargo: {e}"),
            };
        }
    };
    let group = group::Group::led_by(&child);
    let stdout = Collected::from(child.stdout.take(), KEEP_HEAD, KEEP_TAIL);
    let stderr = Collected::from(child.stderr.take(), KEEP_HEAD, KEEP_TAIL);
    let finished = tokio::time::timeout(limit, child.wait()).await;
    let (success, timed_out, failure) = match &finished {
        Ok(Ok(status)) => (status.success(), false, None),
        Ok(Err(e)) => (false, false, Some(format!("could not run cargo: {e}"))),
        Err(_) => (false, true, None),
    };
    if !matches!(finished, Ok(Ok(_))) {
        // Stop the whole group while cargo is still unreaped, so its id can't have been reused,
        // then reap cargo.
        group.kill();
        let _ = child.kill().await;
    }
    // Stop and reap whatever is left in cargo's group: the test binary of a stopped run, or a
    // process a passing test left running. While anything is left in it, the group's id can't
    // be given to another.
    group.finish().await;
    let deadline = tokio::time::Instant::now() + DRAIN_LIMIT;
    let (stdout, mut stderr) = tokio::join!(stdout.until(deadline), stderr.until(deadline));
    if let Some(failure) = failure {
        if !stderr.is_empty() && !stderr.ends_with('\n') {
            stderr.push('\n');
        }
        stderr.push_str(&failure);
    }
    Ran {
        success,
        timed_out,
        stdout,
        stderr,
    }
}

/// The start and the end of a stream of output, with what's between them counted and dropped.
struct Kept {
    head: Vec<u8>,
    tail: std::collections::VecDeque<u8>,
    dropped: usize,
    /// The last byte dropped, which says whether the tail starts on a whole line.
    last_dropped: u8,
    head_limit: usize,
    tail_limit: usize,
}

impl Kept {
    fn new(head_limit: usize, tail_limit: usize) -> Kept {
        Kept {
            head: Vec::new(),
            tail: std::collections::VecDeque::new(),
            dropped: 0,
            last_dropped: 0,
            head_limit,
            tail_limit,
        }
    }

    fn push(&mut self, mut bytes: &[u8]) {
        let room = self.head_limit - self.head.len();
        let (to_head, rest) = bytes.split_at(room.min(bytes.len()));
        self.head.extend_from_slice(to_head);
        bytes = rest;
        if bytes.len() > self.tail_limit {
            let skip = bytes.len() - self.tail_limit;
            self.dropped += skip + self.tail.len();
            self.last_dropped = bytes[skip - 1];
            self.tail.clear();
            bytes = &bytes[skip..];
        }
        self.tail.extend(bytes);
        let over = self.tail.len().saturating_sub(self.tail_limit);
        if over > 0 {
            self.last_dropped = self.tail[over - 1];
            self.tail.drain(..over);
            self.dropped += over;
        }
    }

    /// The output as text. Where some was dropped, the cut is moved out to whole lines and
    /// marked with a line that says how much is missing.
    fn text(&self) -> String {
        let tail: Vec<u8> = self.tail.iter().copied().collect();
        if self.dropped == 0 {
            let mut all = self.head.clone();
            all.extend_from_slice(&tail);
            return String::from_utf8_lossy(&all).into_owned();
        }
        let head_end = self
            .head
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(0, |at| at + 1);
        let tail_start = if self.last_dropped == b'\n' {
            0
        } else {
            tail.iter().position(|&b| b == b'\n').map_or(0, |at| at + 1)
        };
        let dropped = self.dropped + (self.head.len() - head_end) + tail_start;
        format!(
            "{}[{dropped} bytes of output were cut here]\n{}",
            String::from_utf8_lossy(&self.head[..head_end]),
            String::from_utf8_lossy(&tail[tail_start..])
        )
    }
}

/// One of cargo's output pipes, read to the end on a task of its own so cargo never blocks on a
/// full pipe. What has been read so far is still there if the end never comes. Dropping it
/// stops the reading.
struct Collected {
    kept: Arc<Mutex<Kept>>,
    task: Option<tokio::task::JoinHandle<()>>,
}

impl Collected {
    fn from(
        pipe: Option<impl AsyncRead + Unpin + Send + 'static>,
        head_limit: usize,
        tail_limit: usize,
    ) -> Collected {
        let kept = Arc::new(Mutex::new(Kept::new(head_limit, tail_limit)));
        let task = pipe.map(|mut pipe| {
            let kept = kept.clone();
            tokio::spawn(async move {
                let mut chunk = [0u8; 8192];
                while let Ok(n @ 1..) = pipe.read(&mut chunk).await {
                    kept.lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .push(&chunk[..n]);
                }
            })
        });
        Collected { kept, task }
    }

    /// Everything kept by the time the pipe closes, or by `deadline` if it doesn't.
    async fn until(mut self, deadline: tokio::time::Instant) -> String {
        if let Some(task) = self.task.as_mut() {
            let _ = tokio::time::timeout_at(deadline, &mut *task).await;
        }
        // Stop reading before taking the text, so nothing more arrives (`Drop` aborts too).
        if let Some(task) = self.task.take() {
            task.abort();
        }
        self.kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .text()
    }
}

impl Drop for Collected {
    fn drop(&mut self) {
        if let Some(task) = &self.task {
            task.abort();
        }
    }
}

/// Stop every check's processes that are still running. The engine's signal handlers call it
/// before the engine exits, since cargo runs in a group of its own that a terminal's signals
/// don't reach.
pub fn kill_running() {
    group::kill_all();
}

/// On the first of these signals, stop every check's processes and exit with the usual status
/// for the signal (128 plus its number). Call it from inside the runtime; the handlers are in
/// place when it returns.
#[cfg(unix)]
pub fn exit_on(signals: &[tokio::signal::unix::SignalKind]) -> std::io::Result<()> {
    use tokio::signal::unix::SignalKind;
    // Under `nohup`, SIGHUP is ignored, and a handler would undo that: the engine would stop
    // when the terminal closed. So a hang-up that is ignored stays ignored.
    let leave_alone = signals.contains(&SignalKind::hangup()) && hangup_is_ignored();
    let mut streams = signals
        .iter()
        .filter(|&&kind| !(leave_alone && kind == SignalKind::hangup()))
        .map(|&kind| Ok((kind, tokio::signal::unix::signal(kind)?)))
        .collect::<std::io::Result<Vec<_>>>()?;
    tokio::spawn(async move {
        let waits = streams.iter_mut().map(|(kind, stream)| {
            Box::pin(async move {
                stream.recv().await;
                *kind
            })
        });
        let (kind, _, _) = futures::future::select_all(waits).await;
        kill_running();
        std::process::exit(128 + kind.as_raw_value());
    });
    Ok(())
}

/// Is SIGHUP ignored in this process, as `nohup` leaves it? An ignored signal stays ignored
/// across `exec`, and a shell can't reset one it was started with, so a shell that sends itself
/// SIGHUP survives it only if it was ignored here. (Reading the disposition directly takes
/// `sigaction`, which is `unsafe`.) Ask before installing any handler for it: a handler isn't
/// inherited, so after that the shell would see the default. If the shell can't be run, the
/// answer is no.
#[cfg(unix)]
fn hangup_is_ignored() -> bool {
    std::process::Command::new("sh")
        .args(["-c", "kill -HUP $$"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// Stopping cargo's process group, and reaping what was in it.
#[cfg(unix)]
mod group {
    use rustix::io::Errno;
    use rustix::process::{Pid, Signal, WaitOptions, kill_process_group, waitpgid};
    use std::sync::{Mutex, PoisonError};
    use std::time::Duration;

    /// The groups of the checks running now, for the signal handlers.
    static LIVE: Mutex<Vec<Pid>> = Mutex::new(Vec::new());

    fn live() -> std::sync::MutexGuard<'static, Vec<Pid>> {
        LIVE.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn kill_all() {
        for &pid in live().iter() {
            let _ = kill_process_group(pid, Signal::KILL);
        }
    }

    /// The group cargo leads, listed as live until `finish`. Dropping it before then (a check
    /// abandoned part way) stops everything in the group; `kill_on_drop` alone would stop only
    /// cargo.
    pub(super) struct Group(Option<Pid>);

    impl Group {
        pub(super) fn led_by(child: &tokio::process::Child) -> Group {
            let pid = child
                .id()
                .and_then(|id| i32::try_from(id).ok())
                .and_then(Pid::from_raw);
            if let Some(pid) = pid {
                live().push(pid);
            }
            Group(pid)
        }

        /// SIGKILL everything in the group: cargo, the test binary and anything they started.
        pub(super) fn kill(&self) {
            if let Some(pid) = self.0 {
                let _ = kill_process_group(pid, Signal::KILL);
            }
        }

        /// Once cargo has been reaped: stop what's left in the group, and reap it where the
        /// engine is its parent. Cargo's children are orphaned when cargo goes; where the engine
        /// is their new parent (PID 1 in a container, or a subreaper), nothing else will reap
        /// them. Where it isn't, there's nothing to wait for (ECHILD) and this returns at once.
        pub(super) async fn finish(mut self) {
            let Some(pid) = self.0 else { return };
            self.kill();
            for _ in 0..100 {
                match waitpgid(pid, WaitOptions::NOHANG) {
                    // Reaped one, or interrupted: go round again.
                    Ok(Some(_)) | Err(Errno::INTR) => {}
                    // Still dying.
                    Ok(None) => tokio::time::sleep(Duration::from_millis(10)).await,
                    // No children left in the group.
                    Err(_) => break,
                }
            }
            self.forget();
        }

        fn forget(&mut self) {
            if let Some(pid) = self.0.take() {
                live().retain(|&p| p != pid);
            }
        }
    }

    impl Drop for Group {
        fn drop(&mut self) {
            self.kill();
            self.forget();
        }
    }
}

/// Without process groups, stopping cargo is all there is.
#[cfg(not(unix))]
mod group {
    pub(super) fn kill_all() {}

    pub(super) struct Group;

    impl Group {
        pub(super) fn led_by(_child: &tokio::process::Child) -> Group {
            Group
        }

        #[expect(clippy::unused_self, reason = "the same shape as the unix version")]
        pub(super) fn kill(&self) {}

        #[expect(clippy::unused_async, reason = "the same shape as the unix version")]
        pub(super) async fn finish(self) {}
    }
}

/// Drop cargo's progress chatter, keep diagnostics.
fn tidy_stderr(stderr: &str) -> String {
    stderr
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            !(t.starts_with("Compiling ")
                || t.starts_with("Finished ")
                || t.starts_with("Running ")
                || t.starts_with("Checking ")
                || t.starts_with("Downloading ")
                || t.starts_with("Downloaded ")
                || t.starts_with("Updating ")
                || t.starts_with("Locking ")
                || t.starts_with("Adding ")
                || t.starts_with("Blocking ")
                || t.starts_with("Doc-tests "))
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Parse libtest's human output.
pub fn parse_test_output(stdout: &str) -> (bool, Vec<TestResult>) {
    let ran = stdout.contains("\nrunning ") || stdout.starts_with("running ");
    let mut tests: Vec<TestResult> = Vec::new();
    for line in stdout.lines() {
        let Some(rest) = line.strip_prefix("test ") else {
            continue;
        };
        let Some((name, verdict)) = rest.rsplit_once(" ... ") else {
            continue;
        };
        let name = name.split(" - ").next().unwrap_or(name).trim();
        let status = match verdict.trim() {
            "ok" => "passed",
            v if v.starts_with("FAILED") => "failed",
            v if v.starts_with("ignored") => "ignored",
            _ => continue,
        };
        tests.push(TestResult {
            name: name.to_string(),
            status,
            output: None,
        });
    }
    // Failure details: "---- name stdout ----" blocks inside the "failures:" section.
    let mut current: Option<(String, String)> = None;
    let mut blocks: Vec<(String, String)> = Vec::new();
    for line in stdout.lines() {
        if let Some(name) = line
            .strip_prefix("---- ")
            .and_then(|l| l.strip_suffix(" ----"))
        {
            if let Some(b) = current.take() {
                blocks.push(b);
            }
            let name = name
                .trim_end_matches(" stdout")
                .trim_end_matches(" stderr")
                .to_string();
            current = Some((name, String::new()));
        } else if line == "failures:" || line.starts_with("test result:") {
            if let Some(b) = current.take() {
                blocks.push(b);
            }
        } else if let Some((_, text)) = current.as_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    if let Some(b) = current.take() {
        blocks.push(b);
    }
    for (name, text) in blocks {
        if let Some(t) = tests.iter_mut().find(|t| t.name == name) {
            let text = text
                .lines()
                .filter(|l| !l.starts_with("note: run with `RUST_BACKTRACE"))
                .collect::<Vec<_>>()
                .join("\n");
            t.output = Some(text.trim().to_string());
        }
    }
    (ran, tests)
}

/// Does libtest's name for a test (`inner::quick` for a test in a module) belong to this name
/// from the source?
fn is_named(reported: &str, name: &str) -> bool {
    reported == name
        || reported
            .strip_suffix(name)
            .is_some_and(|path| path.ends_with("::"))
}

/// Keep the order the author wrote the tests in, where we know it.
fn sort_as_written(tests: &mut [TestResult], expected: &[String]) {
    tests.sort_by_key(|t| {
        expected
            .iter()
            .position(|n| is_named(&t.name, n))
            .unwrap_or(usize::MAX)
    });
}

/// What to say when the tests were stopped for taking too long. `unfinished` names the tests
/// libtest hadn't reported by then: the one that hung, and any still waiting for a thread.
fn stopped_message(limit: Duration, unfinished: &[String]) -> String {
    naming_unfinished(
        format!(
            "The tests were stopped after {} seconds. Something never finished: a loop with no way out, or code waiting for a message, a lock or a wake-up that never comes.",
            limit.as_secs()
        ),
        unfinished,
    )
}

/// A message about a run that ended early, then the tests libtest hadn't reported by then.
fn naming_unfinished(mut message: String, unfinished: &[String]) -> String {
    if !unfinished.is_empty() {
        message.push_str(&format!(
            "\n\nThese hadn't finished: {}.",
            unfinished.join(", ")
        ));
    }
    message
}

/// What to say when the test binary died before libtest finished: an abort, a crash or a signal.
fn crashed_message(unfinished: &[String]) -> String {
    naming_unfinished(
        "The test run stopped before it finished: the test program crashed or was aborted, so some tests have no result.".into(),
        unfinished,
    )
}

/// libtest's own text after the last test it reported, on stdout: where a test's captured output
/// and panic message land when the binary dies before printing its failures.
fn stdout_after_the_last_result(stdout: &str) -> String {
    let lines: Vec<&str> = stdout.lines().collect();
    let from = lines
        .iter()
        .rposition(|l| is_verdict_line(l) || tests_announced(l).is_some())
        .map_or(0, |at| at + 1);
    lines[from..]
        .iter()
        .filter(|l| !l.starts_with("note: run with `RUST_BACKTRACE"))
        .copied()
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// What to say when Miri was stopped for taking too long, which is more often a test too big for
/// it than a hang.
fn miri_stopped_message(limit: Duration, unfinished: &[String]) -> String {
    naming_unfinished(
        format!(
            "Miri was stopped after {} seconds. Miri runs code far more slowly than a normal test run, so a test with long loops or thousands of allocations can take minutes under it. If the stage's other tests finish quickly, that is more likely than a hang: keep what the tests do under Miri small.",
            limit.as_secs()
        ),
        unfinished,
    )
}

/// A stopped run's message, then whatever cargo had written to stderr by then (warnings, say).
fn with_output_so_far(message: String, stderr: &str) -> String {
    let so_far = tidy_stderr(stderr);
    if so_far.is_empty() {
        message
    } else {
        format!("{message}\n\n{so_far}")
    }
}

/// The rows for a run that was stopped: the tests libtest had reported by then, and each
/// expected test it hadn't, as not run. libtest only prints a test's own output once every test
/// has finished, so there is none for any of them.
fn rows_once_stopped(stdout: &str, expected: &[String]) -> Vec<TestResult> {
    let (_, mut tests) = parse_test_output(stdout);
    let unfinished: Vec<TestResult> = expected
        .iter()
        .filter(|n| !tests.iter().any(|t| is_named(&t.name, n)))
        .map(|n| TestResult {
            name: n.clone(),
            status: "not-run",
            output: None,
        })
        .collect();
    tests.extend(unfinished);
    tests
}

/// How a test file is run: by cargo with the default toolchain, or under Miri with the pinned
/// nightly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Under {
    Cargo,
    Miri,
}

impl Under {
    fn kind(self) -> &'static str {
        match self {
            Under::Cargo => "test",
            Under::Miri => "miri",
        }
    }

    fn toolchain(self, env: &CheckEnv) -> Option<&str> {
        match self {
            Under::Cargo => None,
            Under::Miri => Some(&env.miri_toolchain),
        }
    }

    fn limit(self, env: &CheckEnv) -> Duration {
        match self {
            Under::Cargo => env.test_timeout,
            Under::Miri => env.miri_timeout,
        }
    }

    fn stopped_message(self, limit: Duration, unfinished: &[String]) -> String {
        match self {
            Under::Cargo => stopped_message(limit, unfinished),
            Under::Miri => miri_stopped_message(limit, unfinished),
        }
    }
}

/// The features a test build turns on: `on` beside the package's default features, or in place
/// of them with `no_default`.
#[derive(Debug, Clone, Copy, Default)]
struct Features<'a> {
    on: &'a [String],
    no_default: bool,
}

#[cfg(test)]
impl<'a> Features<'a> {
    /// These features beside the default ones.
    fn on(on: &'a [String]) -> Self {
        Features {
            on,
            no_default: false,
        }
    }
}

/// cargo's arguments to build a test target (`--no-run`) and then to run it, with the same
/// features both times so the run doesn't rebuild.
fn test_commands(under: Under, target: &str, features: Features<'_>) -> [Vec<String>; 2] {
    let mut base: Vec<String> = match under {
        Under::Cargo => vec![],
        Under::Miri => vec!["miri".into()],
    };
    base.extend(["test".into(), "--test".into(), target.into()]);
    if features.no_default {
        base.push("--no-default-features".into());
    }
    if !features.on.is_empty() {
        base.push("--features".into());
        base.push(features.on.join(","));
    }
    ["--no-run", "--no-fail-fast"].map(|last| {
        let mut args = base.clone();
        args.push(last.into());
        args
    })
}

/// The runner's title for a `test` check: "Tests" for the stage's own tests, "Tests with the
/// serde feature" for one with features, "Tests with no default features" for one without them,
/// and "Tests in `tests/card_text.rs`" for another file.
fn tests_title(target: Option<&str>, features: Features<'_>) -> String {
    let named = match features.on {
        [] => None,
        [one] => Some(format!("the {one} feature")),
        [rest @ .., last] => Some(format!("the {} and {last} features", rest.join(", "))),
    };
    match (features.no_default, named) {
        (false, None) => {
            target.map_or_else(|| "Tests".into(), |t| format!("Tests in tests/{t}.rs"))
        }
        (false, Some(named)) => format!("Tests with {named}"),
        (true, None) => "Tests with no default features".into(),
        (true, Some(named)) => format!("Tests with no default features and {named}"),
    }
}

/// The verdict once the tests have run: they must pass, and at least one must have run, or
/// nothing checked the code. The message, if any, replaces the compiler's output; a run that
/// failed keeps that output, since a crash may have stopped libtest before it named any test.
fn tests_verdict(target: &str, success: bool, tests: &[TestResult]) -> (Outcome, Option<String>) {
    if !success || tests.iter().any(|t| t.status == "failed") {
        (Outcome::Failed, None)
    } else if tests.iter().all(|t| t.status == "ignored") {
        (
            Outcome::Failed,
            Some(format!(
                "No tests ran from tests/{target}.rs. Add at least one #[test]: an ignored test doesn't count."
            )),
        )
    } else {
        (Outcome::Passed, None)
    }
}

/// The runner's title for a `miri` check: a `test` check's title, under Miri.
fn miri_title(target: Option<&str>, features: Features<'_>) -> String {
    format!("{} under Miri", tests_title(target, features))
}

/// Build and run `tests/<target>.rs`. `expected` is the test names in the starter's copy of the
/// file, listed before a build works and kept in the author's order; `None` when the learner
/// writes the file, and then the names come from their copy.
async fn run_tests(
    dir: &Path,
    env: &CheckEnv,
    target: &str,
    features: Features<'_>,
    expected: Option<&[String]>,
    title: String,
) -> CheckItem {
    run_tests_noting_a_stop(Under::Cargo, dir, env, target, features, expected, title)
        .await
        .0
}

/// Why Miri can't run here, or `None` if it can: the pinned toolchain, its Miri, and the
/// standard library's source, which Miri builds its own copy of the standard library from, must
/// all be installed. Each check asks again, so installing them mid-session is enough.
async fn miri_missing(dir: &Path, env: &CheckEnv) -> Option<String> {
    let toolchain = env.miri_toolchain.as_str();
    let install =
        format!("rustup toolchain install {toolchain} --profile minimal --component miri,rust-src");
    let mut message = format!(
        "Miri didn't run: it needs the {toolchain} toolchain with its miri and rust-src components, and they aren't installed here. The stage's other checks decide whether it passes. To run Miri too, install them and run the checks again:\n\n    {install}"
    );
    let version = cargo_on(
        Some(toolchain),
        dir,
        env,
        &["miri", "--version"],
        PROBE_TIMEOUT,
    )
    .await;
    if !version.success {
        // Without rustup, cargo reads `+toolchain` as the name of a command it doesn't have.
        if version.stderr.contains("no such command") {
            message.push_str(
                "\n\nThat command is rustup's, the Rust toolchain installer, which isn't on this machine: see https://rustup.rs",
            );
        }
        return Some(message);
    }
    // With MIRI_SYSROOT set, cargo-miri uses that standard library as it is and never builds one
    // (the image's), so it must hold one for this machine, and no source is needed.
    if let Some(sysroot) = miri_sysroot_set(env) {
        let host = rustc_says(toolchain, &["-vV"]).await.and_then(|out| {
            out.lines()
                .find_map(|l| l.strip_prefix("host: "))
                .map(|h| h.trim().to_string())
        });
        return match host {
            Some(host) if holds_std_for(Path::new(&sysroot), &host) => None,
            _ => Some(format!(
                "Miri didn't run: MIRI_SYSROOT is set to {}, which doesn't hold a standard library for Miri. The stage's other checks decide whether it passes. To run Miri too, unset MIRI_SYSROOT, or build one there with `cargo +{toolchain} miri setup`, then run the checks again.",
                Path::new(&sysroot).display()
            )),
        };
    }
    let sysroot = rustc_says(toolchain, &["--print", "sysroot"]).await;
    let has_source = sysroot.is_some_and(|out| {
        Path::new(out.trim())
            .join("lib/rustlib/src/rust/library")
            .is_dir()
    });
    (!has_source).then_some(message)
}

/// What `rustc +toolchain <args>` prints, if it runs and succeeds.
async fn rustc_says(toolchain: &str, args: &[&str]) -> Option<String> {
    let out = tokio::time::timeout(
        PROBE_TIMEOUT,
        Command::new("rustc")
            .arg(format!("+{toolchain}"))
            .args(args)
            .env("RUSTUP_AUTO_INSTALL", "0")
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Does a sysroot hold a built standard library for `target`, a
/// `lib/rustlib/<target>/lib/libstd-*.rlib`?
fn holds_std_for(sysroot: &Path, target: &str) -> bool {
    let lib = sysroot.join("lib/rustlib").join(target).join("lib");
    std::fs::read_dir(lib).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            name.starts_with("libstd-") && name.ends_with(".rlib")
        })
    })
}

/// `MIRI_SYSROOT` as cargo will see it, if it is set.
fn miri_sysroot_set(env: &CheckEnv) -> Option<std::ffi::OsString> {
    env.cargo_env
        .iter()
        .rev()
        .find(|(k, _)| k == "MIRI_SYSROOT")
        .map(|(_, v)| std::ffi::OsString::from(v))
        .or_else(|| std::env::var_os("MIRI_SYSROOT"))
}

/// cargo-miri builds Miri's own copy of the standard library the first time it runs for a
/// toolchain, and that needs the crates the standard library uses: offline, with none cached, it
/// fails before anything of the learner's is built.
fn miri_setup_failed(stderr: &str) -> bool {
    stderr.lines().any(|l| {
        l.contains("Preparing a sysroot for Miri")
            && l.contains("fatal error: failed to build sysroot")
    })
}

/// The skipped row for a Miri that couldn't build its standard library; `output` is what it said,
/// tidied: a "fatal error" line, the cargo command it ran (long, and left out here), and cargo's
/// own errors after "stderr:".
fn miri_setup_message(toolchain: &str, output: &str) -> String {
    let fatal = output
        .lines()
        .find_map(|l| l.find("fatal error").map(|at| &l[at..]))
        .unwrap_or("fatal error: failed to build sysroot");
    let cargo_said = output
        .lines()
        .skip_while(|l| l.trim() != "stderr:")
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .take(4);
    let said: Vec<&str> = std::iter::once(fatal).chain(cargo_said).collect();
    format!(
        "Miri didn't run: it couldn't build its own copy of the standard library, which it does once for each toolchain and which needs a network connection that first time. The stage's other checks decide whether it passes. To run Miri too, run this once while online, then run the checks again:\n\n    cargo +{toolchain} miri setup\n\nWhat Miri said:\n\n{}",
        said.join("\n")
    )
}

/// A `miri` check: the stage's tests under Miri, once the checks before it pass. Skipped when
/// Miri isn't installed, whatever came before, so the learner hears about it from the start.
async fn run_miri(
    dir: &Path,
    env: &CheckEnv,
    target: &str,
    features: Features<'_>,
    expected: Option<&[String]>,
    title: String,
    earlier: &[CheckItem],
) -> CheckItem {
    let ready = earlier.iter().all(|i| ran_clean(i.status));
    // An earlier check that built and passed shows the code builds on stable.
    let built_on_stable = earlier.iter().any(|i| {
        i.status == Outcome::Passed
            && matches!(
                i.kind,
                "test" | "unit" | "doctest" | "regression" | "clippy"
            )
    });
    if let Some(message) = miri_missing(dir, env).await {
        return CheckItem {
            kind: "miri",
            title,
            status: Outcome::Skipped,
            tests: Vec::new(),
            output: message,
            waiting: false,
        };
    }
    if !ready {
        // Miri is slow, and undefined behaviour is worth hunting only in code that works.
        return CheckItem::waiting("miri", title);
    }
    let mut item =
        run_tests_noting_a_stop(Under::Miri, dir, env, target, features, expected, title)
            .await
            .0;
    if item.status == Outcome::BuildError {
        if miri_setup_failed(&item.output) {
            item.status = Outcome::Skipped;
            item.tests.clear();
            item.output = miri_setup_message(&env.miri_toolchain, &item.output);
        } else if built_on_stable {
            // A feature the nightly has changed or dropped, say: still the learner's to fix.
            item.output = format!(
                "This builds with the stable toolchain but not with {}, which Miri needs.\n\n{}",
                env.miri_toolchain, item.output
            );
        }
    }
    item
}

/// Miri stops the whole test binary at the first undefined behaviour it finds, so libtest never
/// reports that test or prints its summary: stdout ends `test <name> ... ` with no verdict.
/// The test that was running fails, with Miri's report as its output, and the rest are not run.
fn rows_once_miri_stopped(stdout: &str, expected: &[String], report: &str) -> Vec<TestResult> {
    let mut tests = rows_once_stopped(stdout, expected);
    let running = stdout
        .lines()
        .last()
        .and_then(|l| l.strip_prefix("test "))
        .and_then(|l| l.trim_end().strip_suffix(" ..."))
        .map(str::trim);
    if let Some(running) = running
        && let Some(t) = tests
            .iter_mut()
            .find(|t| t.status == "not-run" && is_named(running, &t.name))
    {
        t.status = "failed";
        t.output = Some(report.to_string());
    }
    tests
}

/// The row for a test run that was stopped for taking too long.
fn stopped_tests(
    under: Under,
    ran: &Ran,
    expected: &[String],
    limit: Duration,
    title: String,
) -> CheckItem {
    let mut tests = rows_once_stopped(&ran.stdout, expected);
    sort_as_written(&mut tests, expected);
    let unfinished: Vec<String> = tests
        .iter()
        .filter(|t| t.status == "not-run")
        .map(|t| t.name.clone())
        .collect();
    CheckItem {
        kind: under.kind(),
        title,
        status: Outcome::Failed,
        tests,
        output: with_output_so_far(under.stopped_message(limit, &unfinished), &ran.stderr),
        waiting: false,
    }
}

/// The rows and output for a test binary that died with libtest part way: what finished keeps
/// its result, what didn't is named, and the panic message libtest had captured, which it leaves
/// on stdout, goes back in before cargo's stderr.
fn after_a_crash(
    stdout: &str,
    expected: &[String],
    diagnostics: &str,
) -> (Vec<TestResult>, String) {
    let mut tests = rows_once_stopped(stdout, expected);
    sort_as_written(&mut tests, expected);
    let unfinished: Vec<String> = tests
        .iter()
        .filter(|t| t.status == "not-run")
        .map(|t| t.name.clone())
        .collect();
    let output = [
        crashed_message(&unfinished),
        stdout_after_the_last_result(stdout),
        diagnostics.to_string(),
    ]
    .into_iter()
    .filter(|p| !p.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n");
    (tests, output)
}

/// A libtest line reporting one test: `test name ... ok`, `... FAILED` or `... ignored`.
fn is_verdict_line(line: &str) -> bool {
    line.strip_prefix("test ")
        .and_then(|rest| rest.rsplit_once(" ... "))
        .is_some_and(|(_, verdict)| {
            let v = verdict.trim();
            v == "ok" || v.starts_with("FAILED") || v.starts_with("ignored")
        })
}

/// The number of tests in libtest's header line, `running 3 tests`.
fn tests_announced(line: &str) -> Option<usize> {
    let n = line.strip_prefix("running ")?;
    let n = n
        .strip_suffix(" tests")
        .or_else(|| n.strip_suffix(" test"))?;
    n.parse().ok()
}

/// Did libtest finish the run and print its own summary? The summary comes after the last test's
/// verdict, and its passed, failed and ignored add up to the count libtest announced at the start,
/// so a summary-looking line the learner's code printed, which libtest dumps on stdout when the
/// binary dies, doesn't pass for one. An exit status says nothing: a test that calls
/// `process::exit(0)` ends the run with status 0 and no summary.
fn libtest_finished(stdout: &str) -> bool {
    static SUMMARY: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",
        )
        .unwrap()
    });
    let lines: Vec<&str> = stdout.lines().collect();
    let Some((header, announced)) = lines
        .iter()
        .enumerate()
        .find_map(|(i, l)| tests_announced(l).map(|n| (i, n)))
    else {
        return false;
    };
    let after = lines
        .iter()
        .rposition(|l| is_verdict_line(l))
        .map_or(header, |at| at.max(header));
    lines[after + 1..].iter().any(|l| {
        SUMMARY.captures(l).is_some_and(|c| {
            let n = |i: usize| c[i].parse::<usize>().unwrap_or(usize::MAX / 4);
            n(1) + n(2) + n(3) == announced
        })
    })
}

/// A test run's stderr, tidied. Cargo's "test failed, to rerun pass ..." trailer adds nothing the
/// test list doesn't say, once libtest has finished, so it goes. If libtest didn't finish (an
/// abort, a signal), the trailer stays: it names the signal. Under Miri, its report ends
/// "error: aborting due to ..." before the trailer, and says more than the trailer does.
fn test_run_stderr(under: Under, ran: &Ran, tests_ran: bool) -> String {
    let mut diagnostics = tidy_stderr(&ran.stderr);
    let reported = libtest_finished(&ran.stdout)
        || (under == Under::Miri && diagnostics.contains("error: aborting due to"));
    if tests_ran
        && reported
        && let Some(at) = diagnostics.find("error: test failed, to rerun")
    {
        diagnostics.truncate(at);
        diagnostics = diagnostics.trim().to_string();
    }
    diagnostics
}

/// How a test run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ended {
    /// libtest finished, or never started (a build error, a missing file).
    Normally,
    /// Stopped for taking too long.
    Stopped,
    /// The test binary died before libtest finished: an abort, a crash or a signal.
    Died,
}

/// `run_tests`, and how the run ended; under Miri for a `miri` check.
async fn run_tests_noting_a_stop(
    under: Under,
    dir: &Path,
    env: &CheckEnv,
    target: &str,
    features: Features<'_>,
    expected: Option<&[String]>,
    title: String,
) -> (CheckItem, Ended) {
    let learners;
    let expected = if let Some(names) = expected {
        names
    } else {
        let file = dir.join("tests").join(format!("{target}.rs"));
        let Ok(source) = std::fs::read_to_string(file) else {
            return (
                CheckItem {
                    kind: under.kind(),
                    title,
                    status: Outcome::Failed,
                    tests: Vec::new(),
                    output: format!(
                        "tests/{target}.rs doesn't exist yet. Create it and add at least one #[test]."
                    ),
                    waiting: false,
                },
                Ended::Normally,
            );
        };
        learners = crate::content::test_names_in(&source);
        &learners
    };
    let [build_args, run_args] = test_commands(under, target, features);
    let build_args: Vec<&str> = build_args.iter().map(String::as_str).collect();
    let run_args: Vec<&str> = run_args.iter().map(String::as_str).collect();
    let not_run = || -> Vec<TestResult> {
        expected
            .iter()
            .map(|n| TestResult {
                name: n.clone(),
                status: "not-run",
                output: None,
            })
            .collect()
    };
    let build_error = |output: String| CheckItem {
        kind: under.kind(),
        title: title.clone(),
        status: Outcome::BuildError,
        tests: not_run(),
        output,
        waiting: false,
    };
    // Build first with a generous limit, then run with a short one to catch infinite loops.
    let toolchain = under.toolchain(env);
    let built = cargo_on(toolchain, dir, env, &build_args, BUILD_TIMEOUT).await;
    if !built.success {
        let output = if built.timed_out {
            "The build took too long and was stopped.".into()
        } else {
            tidy_stderr(&built.stderr)
        };
        return (build_error(output), Ended::Normally);
    }
    let limit = under.limit(env);
    let ran = cargo_on(toolchain, dir, env, &run_args, limit).await;
    if ran.timed_out {
        return (
            stopped_tests(under, &ran, expected, limit, title),
            Ended::Stopped,
        );
    }
    let (tests_ran, mut tests) = parse_test_output(&ran.stdout);
    let mut diagnostics = test_run_stderr(under, &ran, tests_ran);
    if !tests_ran {
        return (build_error(diagnostics), Ended::Normally);
    }
    let finished = libtest_finished(&ran.stdout);
    let miri_found = under == Under::Miri && diagnostics.contains("error: aborting due to");
    let mut ended = Ended::Normally;
    if !finished && miri_found {
        tests = rows_once_miri_stopped(&ran.stdout, expected, &diagnostics);
    } else if !finished {
        ended = Ended::Died;
        (tests, diagnostics) = after_a_crash(&ran.stdout, expected, &diagnostics);
    }
    sort_as_written(&mut tests, expected);
    let (status, message) = tests_verdict(target, ran.success && ended != Ended::Died, &tests);
    (
        CheckItem {
            kind: under.kind(),
            title,
            status,
            tests,
            output: message.unwrap_or(diagnostics),
            waiting: false,
        },
        ended,
    )
}

async fn run_clippy(dir: &Path, env: &CheckEnv) -> CheckItem {
    let ran = cargo(
        dir,
        env,
        &["clippy", "--all-targets", "--", "-D", "warnings"],
        BUILD_TIMEOUT,
    )
    .await;
    let output = tidy_stderr(&ran.stderr);
    let status = if ran.success {
        Outcome::Passed
    } else if output.contains("error[E") {
        Outcome::BuildError
    } else {
        Outcome::Failed
    };
    CheckItem {
        kind: "clippy",
        title: "Clippy is clean".into(),
        status,
        tests: Vec::new(),
        output,
        waiting: false,
    }
}

/// What a `deny` check says when the workspace has no `deny.toml`. cargo-deny itself would fall
/// back to its default policy, which allows no licence, and fail every crate for it.
const NO_DENY_TOML: &str = "There's no deny.toml at the root of the workspace yet. cargo deny check reads the project's policy from it (which licences are allowed, which crates are banned, where crates may come from), and without one it falls back to a default that allows no licence at all. Create deny.toml with the policy the stage asks for, then run the checks again.";

/// The arguments after `cargo` for a `deny` check: offline, so no advisory database or index is
/// fetched, and with the workspace's own `deny.toml`, so cargo-deny never looks above it.
fn deny_args<'a>(subcommand: &'a str, checks: &'a [String]) -> Vec<&'a str> {
    let mut args = vec![subcommand, "--offline", "--config", "deny.toml", "check"];
    args.extend(checks.iter().map(String::as_str));
    args
}

/// Why cargo-deny can't run here, or `None` if it can. Each check asks again, so installing it
/// mid-session is enough.
async fn deny_missing(dir: &Path, env: &CheckEnv) -> Option<String> {
    let version = cargo(
        dir,
        env,
        &[env.deny_subcommand.as_str(), "--version"],
        PROBE_TIMEOUT,
    )
    .await;
    (!version.success).then(|| {
        format!(
            "cargo-deny didn't run: it isn't installed here. The stage's other checks decide whether it passes. To run cargo-deny too, install it and run the checks again:\n\n    cargo install --locked cargo-deny@{}",
            pinned_cargo_deny()
        )
    })
}

/// cargo-deny names files by their full path; the learner knows them by their path in the
/// workspace.
fn relative_to(dir: &Path, report: &str) -> String {
    let mut report = report.to_string();
    // The canonical path first: on macOS the other is often the end of it (`/var/...` and
    // `/private/var/...`).
    let canonical = dir.canonicalize().ok();
    for root in canonical.into_iter().chain([dir.to_path_buf()]) {
        let prefix = format!("{}/", root.display());
        report = report.replace(&prefix, "");
    }
    report
}

/// A `deny` check: `cargo deny check` with the workspace's `deny.toml`. Skipped when cargo-deny
/// isn't installed, whatever came before; it builds nothing, so it never waits on another check.
async fn run_deny(dir: &Path, env: &CheckEnv, checks: &[String]) -> CheckItem {
    let item = |status, output| CheckItem {
        kind: "deny",
        title: format!("cargo deny check {}", checks.join(" ")),
        status,
        tests: Vec::new(),
        output,
        waiting: false,
    };
    if let Some(message) = deny_missing(dir, env).await {
        return item(Outcome::Skipped, message);
    }
    if !dir.join("deny.toml").is_file() {
        return item(Outcome::Failed, NO_DENY_TOML.into());
    }
    let ran = cargo(
        dir,
        env,
        &deny_args(&env.deny_subcommand, checks),
        BUILD_TIMEOUT,
    )
    .await;
    // The diagnostics are on stderr and the one-line summary ("bans ok, licenses FAILED, ...")
    // on stdout.
    let said: Vec<String> = [tidy_stderr(&ran.stderr), ran.stdout.trim().to_string()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect();
    let report = relative_to(dir, &said.join("\n\n"));
    if ran.success {
        item(Outcome::Passed, report)
    } else if ran.timed_out {
        item(
            Outcome::Failed,
            with_output_so_far("cargo deny took too long and was stopped.".into(), &report),
        )
    } else {
        item(Outcome::Failed, report)
    }
}

/// `cargo fmt --check`: the code must already be formatted the way rustfmt would format it.
async fn run_fmt(dir: &Path, env: &CheckEnv) -> CheckItem {
    let ran = cargo(dir, env, &["fmt", "--check"], BUILD_TIMEOUT).await;
    let (status, output) = if ran.success {
        (Outcome::Passed, String::new())
    } else if ran.stdout.trim().is_empty() {
        // rustfmt couldn't parse the code, or isn't installed.
        (Outcome::BuildError, tidy_stderr(&ran.stderr))
    } else {
        let mut diff: Vec<&str> = ran.stdout.lines().take(60).collect();
        if ran.stdout.lines().count() > 60 {
            diff.push("...");
        }
        (
            Outcome::Failed,
            format!(
                "Run `cargo fmt` to fix the formatting. rustfmt would change:\n\n{}",
                diff.join("\n")
            ),
        )
    };
    CheckItem {
        kind: "fmt",
        title: "Formatted with rustfmt".into(),
        status,
        tests: Vec::new(),
        output,
        waiting: false,
    }
}

/// `cargo test --doc`: every example in the docs must compile and pass.
async fn run_doctest(dir: &Path, env: &CheckEnv) -> CheckItem {
    let ran = cargo(dir, env, &["test", "--doc"], BUILD_TIMEOUT).await;
    let (tests_ran, _) = parse_test_output(&ran.stdout);
    // Doc test lines read "test src/lib.rs - mean (line 12) ... ok"; keep the item and line.
    let tests: Vec<TestResult> = ran
        .stdout
        .lines()
        .filter_map(|line| {
            let (name, verdict) = line.strip_prefix("test ")?.rsplit_once(" ... ")?;
            let status = match verdict.trim() {
                "ok" => "passed",
                v if v.starts_with("FAILED") => "failed",
                _ => return None,
            };
            Some(TestResult {
                name: name
                    .split_once(" - ")
                    .map_or(name, |(_, item)| item)
                    .to_string(),
                status,
                output: None,
            })
        })
        .collect();
    let (status, output) = if !tests_ran {
        (Outcome::BuildError, tidy_stderr(&ran.stderr))
    } else if tests.is_empty() {
        (
            Outcome::Failed,
            "No doc tests found. Add an example in a ```rust block to a doc comment.".to_string(),
        )
    } else if ran.success {
        (Outcome::Passed, String::new())
    } else {
        (Outcome::Failed, ran.stdout.clone())
    };
    CheckItem {
        kind: "doctest",
        title: "Doc tests pass".into(),
        status,
        tests,
        output,
        waiting: false,
    }
}

/// The verdict for `cargo test --lib`: the tests must pass, and there must be at least one.
fn unit_verdict(
    success: bool,
    tests_ran: bool,
    tests: &[TestResult],
    stderr: &str,
) -> (Outcome, String) {
    if !tests_ran {
        (Outcome::BuildError, tidy_stderr(stderr))
    } else if tests.iter().all(|t| t.status == "ignored") {
        // No tests at all, or only #[ignore]d ones: nothing actually checked the code.
        (
            Outcome::Failed,
            "No unit tests found. Add a #[cfg(test)] mod tests with at least one #[test] to src/lib.rs."
                .to_string(),
        )
    } else if success {
        (Outcome::Passed, String::new())
    } else {
        (Outcome::Failed, String::new())
    }
}

/// `cargo test --lib`: the tests in the library (src/lib.rs or its modules) must pass, and there
/// must be at least one.
async fn run_unit(dir: &Path, env: &CheckEnv) -> CheckItem {
    // Like run_tests: build with a generous limit, then run the learner's tests with a short one.
    let built = cargo(dir, env, &["test", "--lib", "--no-run"], BUILD_TIMEOUT).await;
    if !built.success {
        return CheckItem {
            kind: "unit",
            title: "Unit tests pass".into(),
            status: Outcome::BuildError,
            tests: Vec::new(),
            output: if built.timed_out {
                "The build took too long and was stopped.".into()
            } else {
                tidy_stderr(&built.stderr)
            },
            waiting: false,
        };
    }
    let ran = cargo(dir, env, &["test", "--lib"], env.test_timeout).await;
    if ran.timed_out {
        // Unit tests aren't listed before they run, so only the ones that finished have rows.
        return CheckItem {
            kind: "unit",
            title: "Unit tests pass".into(),
            status: Outcome::Failed,
            tests: parse_test_output(&ran.stdout).1,
            output: with_output_so_far(stopped_message(env.test_timeout, &[]), &ran.stderr),
            waiting: false,
        };
    }
    let (tests_ran, tests) = parse_test_output(&ran.stdout);
    let (status, mut output) = unit_verdict(ran.success, tests_ran, &tests, &ran.stderr);
    if status == Outcome::Failed && tests.iter().any(|t| t.status != "ignored") {
        output.clone_from(&ran.stdout);
    }
    CheckItem {
        kind: "unit",
        title: "Unit tests pass".into(),
        status,
        tests,
        output,
        waiting: false,
    }
}

/// Did the regression test fail on the original code? Only if the run was stopped for taking
/// too long, or one of its tests failed or didn't run there. A run that crashed before
/// reporting, or ran no tests, caught nothing. A stop is passed in rather than read from the
/// rows: two tests with the same name in different modules can't be told apart by name, so a
/// stopped run's rows can look complete.
fn failed_on_baseline(tests: &[TestResult], ended: Ended) -> bool {
    ended == Ended::Stopped
        || tests.iter().any(|t| match t.status {
            "failed" => true,
            // A test the binary died before reaching caught nothing.
            "not-run" => ended != Ended::Died,
            _ => false,
        })
}

/// The learner's own test must fail on the untouched starter and pass on their code.
async fn run_regression(
    challenge: &Challenge,
    baseline_src: &Path,
    dir: &Path,
    env: &CheckEnv,
    test: &str,
) -> Vec<CheckItem> {
    let rel = Path::new("tests").join(format!("{test}.rs"));
    let theirs = dir.join(&rel);
    let fail_title = format!("tests/{test}.rs fails on the original code");
    let pass_title = format!("tests/{test}.rs passes on your code");
    let Ok(source) = std::fs::read_to_string(&theirs) else {
        return vec![CheckItem {
            kind: "regression",
            title: fail_title,
            status: Outcome::Failed,
            tests: Vec::new(),
            output: format!(
                "tests/{test}.rs doesn't exist yet. Create it and add at least one #[test]."
            ),
            waiting: false,
        }];
    };
    let names = crate::content::test_names_in(&source);
    if names.is_empty() {
        return vec![CheckItem {
            kind: "regression",
            title: fail_title,
            status: Outcome::Failed,
            tests: Vec::new(),
            output: format!("tests/{test}.rs has no #[test] functions yet."),
            waiting: false,
        }];
    }
    // Baseline: pristine starter sources plus only the learner's regression test.
    let baseline = env.scratch_dir.join(format!("{}-baseline", challenge.id));
    let _ = std::fs::remove_dir_all(&baseline);
    let prepared = crate::workspace::copy_tree(baseline_src, &baseline, &|rel| {
        challenge.stage_of_test_file(rel).is_some()
    })
    .and_then(|()| {
        std::fs::create_dir_all(baseline.join("tests"))?;
        std::fs::copy(&theirs, baseline.join(&rel))?;
        Ok(())
    });
    if let Err(e) = prepared {
        return vec![CheckItem {
            kind: "regression",
            title: fail_title,
            status: Outcome::BuildError,
            tests: Vec::new(),
            output: format!("could not prepare the baseline copy: {e:#}"),
            waiting: false,
        }];
    }
    // The baseline is the same package at a different path. Sharing a target directory would let
    // cargo mix up the two builds, so it gets its own.
    let baseline_env = CheckEnv {
        target_dir: env.scratch_dir.join("baseline-target"),
        ..env.clone()
    };
    let (mut on_baseline, ended) = run_tests_noting_a_stop(
        Under::Cargo,
        &baseline,
        &baseline_env,
        test,
        Features::default(),
        Some(&names),
        fail_title.clone(),
    )
    .await;
    on_baseline.kind = "regression";
    on_baseline.title = fail_title;
    on_baseline.status = match on_baseline.status {
        // Inverted: we want to see it fail there.
        Outcome::Failed if failed_on_baseline(&on_baseline.tests, ended) => Outcome::Passed,
        Outcome::Passed => {
            on_baseline.output = "Your test passes on the original, buggy code, so it doesn't catch the bug. A regression test must fail before the fix and pass after it.".into();
            Outcome::Failed
        }
        Outcome::BuildError => {
            on_baseline.output = format!(
                "Your test doesn't compile against the original code. A regression test should only use the API that already existed.\n\n{}",
                on_baseline.output
            );
            Outcome::Failed
        }
        // Crashed before reporting, or ran no tests: it caught nothing, and its output says why.
        Outcome::Failed | Outcome::Running | Outcome::Skipped => Outcome::Failed,
    };
    for t in &mut on_baseline.tests {
        // Shown as evidence, not as a to-do list.
        t.status = match t.status {
            "failed" => "passed",
            "passed" => "failed",
            other => other,
        };
        t.name = format!("{} (fails on original)", t.name);
    }
    let mut on_theirs = run_tests(
        dir,
        env,
        test,
        Features::default(),
        Some(&names),
        pass_title.clone(),
    )
    .await;
    on_theirs.kind = "regression";
    on_theirs.title = pass_title;
    vec![on_baseline, on_theirs]
}

fn run_answer(dir: &Path, file: &str, expect: &str) -> CheckItem {
    let got = std::fs::read_to_string(dir.join(file)).unwrap_or_default();
    let ok = !got.trim().is_empty() && got.trim().eq_ignore_ascii_case(expect.trim());
    CheckItem {
        kind: "answer",
        title: format!("Answer in {file}"),
        status: if ok { Outcome::Passed } else { Outcome::Failed },
        tests: Vec::new(),
        output: if ok {
            String::new()
        } else if got.trim().is_empty() {
            format!("Put your answer in {file}.")
        } else {
            format!("The answer in {file} isn't right yet.")
        },
        waiting: false,
    }
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Rust source with comments removed and every run of whitespace collapsed to one space.
fn normalized(source: &str) -> String {
    collapse_whitespace(&without_comments(source))
}

fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Drop `//` and (nested) `/* */` comments. String, raw string and char literals are copied as
/// they are, so a `//` inside one isn't taken for a comment.
fn without_comments(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let at = |i: usize| chars.get(i).copied();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while let Some(c) = at(i) {
        let start = i;
        match (c, at(i + 1)) {
            ('/', Some('/')) => {
                while at(i).is_some_and(|c| c != '\n') {
                    i += 1;
                }
                continue;
            }
            ('/', Some('*')) => {
                let mut depth = 0;
                while i < chars.len() {
                    match (chars[i], at(i + 1)) {
                        ('/', Some('*')) => {
                            depth += 1;
                            i += 2;
                        }
                        ('*', Some('/')) => {
                            depth -= 1;
                            i += 2;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => i += 1,
                    }
                }
                // Keep the tokens either side apart.
                out.push(' ');
                continue;
            }
            ('"', _) => {
                i += 1;
                while let Some(c) = at(i) {
                    i += if c == '\\' { 2 } else { 1 };
                    if c == '"' {
                        break;
                    }
                }
            }
            ('r', _) if raw_string_can_start(&chars, i) => {
                let hashes = chars[i + 1..].iter().take_while(|&&c| c == '#').count();
                if at(i + 1 + hashes) == Some('"') {
                    i += hashes + 2;
                    while i < chars.len() {
                        let closes = chars[i] == '"'
                            && chars[i + 1..].iter().take_while(|&&c| c == '#').count() >= hashes;
                        i += 1;
                        if closes {
                            i += hashes;
                            break;
                        }
                    }
                } else {
                    i += 1;
                }
            }
            // A char literal: '\n', '\u{2603}', or a single character like '"'.
            ('\'', Some('\\')) => {
                i += 3;
                while at(i).is_some_and(|c| c != '\'') {
                    i += 1;
                }
                i += 1;
            }
            ('\'', _) if at(i + 2) == Some('\'') => i += 3,
            // Anything else, including the ' of a lifetime.
            _ => i += 1,
        }
        out.extend(&chars[start..i.min(chars.len())]);
    }
    out
}

/// An `r` starts a raw string only at the start of a token (`r"`, `r#"`), or after a `b` that does.
fn raw_string_can_start(chars: &[char], i: usize) -> bool {
    let before = |n: usize| i.checked_sub(n).map(|j| chars[j]);
    match before(1) {
        None => true,
        Some('b') => !before(2).is_some_and(is_ident_char),
        Some(c) => !is_ident_char(c),
    }
}

/// Does the normalized source contain `pattern`? Where the pattern starts or ends with a letter,
/// digit or `_`, the match must not run on into a longer word there.
fn contains_construct(normalized: &str, pattern: &str) -> bool {
    let pattern = collapse_whitespace(pattern);
    let word_start = pattern.starts_with(is_ident_char);
    let word_end = pattern.ends_with(is_ident_char);
    let mut from = 0;
    while let Some(found) = normalized[from..].find(&pattern) {
        let at = from + found;
        let before = normalized[..at].chars().next_back();
        let after = normalized[at + pattern.len()..].chars().next();
        let joins_before = word_start && before.is_some_and(is_ident_char);
        let joins_after = word_end && after.is_some_and(is_ident_char);
        if !(joins_before || joins_after) {
            return true;
        }
        from = at + normalized[at..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

/// The verdict for a `source` check; `source` is `None` when the file can't be read.
fn source_verdict(
    file: &str,
    source: Option<&str>,
    needs: &[String],
    forbids: &[String],
) -> (Outcome, String) {
    let Some(source) = source else {
        return (Outcome::Failed, format!("{file} doesn't exist yet."));
    };
    let code = normalized(source);
    let missing = needs
        .iter()
        .filter(|p| !contains_construct(&code, p))
        .map(|p| format!("{file} doesn't use `{p}` yet."));
    let still_there = forbids
        .iter()
        .filter(|p| contains_construct(&code, p))
        .map(|p| format!("{file} still has `{p}`."));
    let problems: Vec<String> = missing.chain(still_there).collect();
    if problems.is_empty() {
        (Outcome::Passed, String::new())
    } else {
        (Outcome::Failed, problems.join("\n"))
    }
}

/// The learner's source file must use every construct in `needs` and none in `forbids`.
pub fn run_source(
    dir: &Path,
    file: &str,
    needs: &[String],
    forbids: &[String],
    message: &str,
) -> CheckItem {
    let source = std::fs::read_to_string(dir.join(file)).ok();
    let (status, output) = source_verdict(file, source.as_deref(), needs, forbids);
    CheckItem {
        kind: "source",
        title: message.to_string(),
        status,
        tests: Vec::new(),
        output,
        waiting: false,
    }
}

/// The outcome of a stage from its checks', or of a run from its stages'. A skipped check counts
/// for nothing either way, so a stage whose only checks were skipped hasn't passed.
fn combine(statuses: impl Iterator<Item = Outcome>) -> Outcome {
    let mut out = Outcome::Passed;
    let (mut ran, mut skipped) = (false, false);
    for s in statuses {
        match s {
            Outcome::BuildError => return Outcome::BuildError,
            Outcome::Failed | Outcome::Running => {
                out = Outcome::Failed;
                ran = true;
            }
            Outcome::Passed => ran = true,
            Outcome::Skipped => skipped = true,
        }
    }
    if skipped && !ran {
        Outcome::Failed
    } else {
        out
    }
}

/// Did a check come out well enough for the checks after it to be worth running? A skipped one
/// doesn't hold them up.
fn ran_clean(status: Outcome) -> bool {
    matches!(status, Outcome::Passed | Outcome::Skipped)
}

/// Run every check of one stage in `dir`. `baseline_src` is the pristine starter.
pub async fn run_stage(
    challenge: &Challenge,
    stage: &Stage,
    dir: &Path,
    baseline_src: &Path,
    env: &CheckEnv,
) -> StageResult {
    let mut items = Vec::new();
    for spec in &stage.checks {
        match spec {
            CheckSpec::Test {
                target,
                features,
                no_default_features,
            } => {
                let features = Features {
                    on: features,
                    no_default: *no_default_features,
                };
                let title = tests_title(target.as_deref(), features);
                let target = target.as_deref().unwrap_or(&stage.id);
                let expected =
                    (!stage.learner_writes(target)).then(|| stage.test_names[target].as_slice());
                items.push(run_tests(dir, env, target, features, expected, title).await);
            }
            CheckSpec::Miri {
                target,
                features,
                no_default_features,
                ..
            } => {
                let features = Features {
                    on: features,
                    no_default: *no_default_features,
                };
                let title = miri_title(target.as_deref(), features);
                let target = target.as_deref().unwrap_or(&stage.id);
                let expected =
                    (!stage.learner_writes(target)).then(|| stage.test_names[target].as_slice());
                let item = run_miri(dir, env, target, features, expected, title, &items).await;
                items.push(item);
            }
            CheckSpec::Clippy => {
                // No point linting code that doesn't build or pass yet.
                if items.iter().all(|i: &CheckItem| ran_clean(i.status)) {
                    items.push(run_clippy(dir, env).await);
                } else {
                    items.push(CheckItem::waiting("clippy", "Clippy is clean".into()));
                }
            }
            CheckSpec::Fmt => items.push(run_fmt(dir, env).await),
            CheckSpec::Deny { checks } => items.push(run_deny(dir, env, checks).await),
            CheckSpec::Doctest => items.push(run_doctest(dir, env).await),
            CheckSpec::Unit => items.push(run_unit(dir, env).await),
            CheckSpec::Regression { test } => {
                items.extend(run_regression(challenge, baseline_src, dir, env, test).await);
            }
            CheckSpec::Answer { file, expect } => items.push(run_answer(dir, file, expect)),
            CheckSpec::Source {
                file,
                needs,
                forbids,
                message,
            } => items.push(run_source(dir, file, needs, forbids, message)),
        }
    }
    StageResult {
        stage: stage.id.clone(),
        status: combine(items.iter().map(|i| i.status)),
        items,
    }
}

pub fn overall(stages: &[StageResult]) -> Outcome {
    combine(stages.iter().map(|s| s.status))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "
running 3 tests
test adds ... ok
test subtracts ... FAILED
test slow ... ignored

failures:

---- subtracts stdout ----

thread 'subtracts' panicked at tests/core.rs:9:5:
assertion `left == right` failed
  left: 3
 right: 1
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    subtracts

test result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
";

    fn uses(source: &str, pattern: &str) -> bool {
        contains_construct(&normalized(source), pattern)
    }

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(std::string::ToString::to_string).collect()
    }

    #[test]
    fn source_check_passes_when_every_need_is_found() {
        let src = "use std::collections::HashSet;\nstruct Door { inside: HashSet<String> }";
        let verdict = source_verdict("src/lib.rs", Some(src), &strings(&["HashSet"]), &[]);
        assert_eq!(verdict, (Outcome::Passed, String::new()));
    }

    #[test]
    fn source_check_names_each_missing_need() {
        let src = "struct Door { inside: Vec<String> }";
        let verdict = source_verdict(
            "src/lib.rs",
            Some(src),
            &strings(&["HashSet", "Vec", "BTreeMap"]),
            &[],
        );
        assert_eq!(
            verdict,
            (
                Outcome::Failed,
                "src/lib.rs doesn't use `HashSet` yet.\nsrc/lib.rs doesn't use `BTreeMap` yet."
                    .to_string()
            )
        );
    }

    #[test]
    fn source_check_names_each_forbidden_construct_still_there() {
        let src = "fn f(x: Option<u32>) -> u32 { match x { Some(n) => n, None => 0 } }";
        let verdict = source_verdict(
            "src/stretch3.rs",
            Some(src),
            &strings(&["unwrap_or"]),
            &strings(&["match", "if let"]),
        );
        assert_eq!(
            verdict,
            (
                Outcome::Failed,
                "src/stretch3.rs doesn't use `unwrap_or` yet.\nsrc/stretch3.rs still has `match`."
                    .to_string()
            )
        );
    }

    #[test]
    fn source_check_fails_on_a_missing_file() {
        let verdict = source_verdict("src/stretch3.rs", None, &[], &strings(&["match"]));
        assert_eq!(
            verdict,
            (
                Outcome::Failed,
                "src/stretch3.rs doesn't exist yet.".to_string()
            )
        );
    }

    #[test]
    fn line_comments_do_not_count() {
        assert!(!uses(
            "// a HashSet would be better\nlet v = Vec::new();",
            "HashSet"
        ));
        assert!(!uses("/// Uses a HashSet\nstruct Door;", "HashSet"));
        assert!(!uses("//! It's all match\nfn f() {}", "match"));
        assert!(uses(
            "let v = 1; // no set here\nlet s: HashSet<u8>;",
            "HashSet"
        ));
    }

    #[test]
    fn block_comments_do_not_count_even_nested() {
        assert!(!uses("/* HashSet */ let v = Vec::new();", "HashSet"));
        assert!(!uses(
            "/* outer /* inner */ still a HashSet comment */ fn f() {}",
            "HashSet"
        ));
        assert!(uses("/* a /* b */ c */ let s: HashSet<u8>;", "HashSet"));
        assert!(uses("let a/*x*/= 1; while/* gap */let", "while let"));
    }

    #[test]
    fn comment_markers_inside_literals_are_not_comments() {
        assert!(uses(
            r#"let url = "http://x"; let s: HashSet<u8>;"#,
            "HashSet"
        ));
        assert!(uses(r#"let s = "/* not a comment"; match x {}"#, "match"));
        assert!(uses(r#"let q = '"'; let s: HashSet<u8>; // "#, "HashSet"));
        assert!(uses(r"let c = '/'; let d = '/'; match x {}", "match"));
        assert!(uses(
            r"fn f<'a>(s: &'a str) -> &'a str { s } // match",
            "&'a str"
        ));
        assert!(!uses(r"fn f<'a>(s: &'a str) {} // match", "match"));
    }

    #[test]
    fn raw_strings_do_not_confuse_the_rest_of_the_file() {
        assert!(uses(r#"let r = r"C:\path\"; match x {}"#, "match"));
        assert!(uses(r##"let r = r#"say "//" here"#; match x {}"##, "match"));
        assert!(!uses(r##"let r = r#"a "# ; // match"##, "match"));
        assert!(uses(r##"let b = br#"/*"#; match x {}"##, "match"));
    }

    #[test]
    fn string_contents_still_count() {
        assert!(uses(r#"let s = "HashSet";"#, "HashSet"));
    }

    #[test]
    fn whitespace_runs_match_one_space() {
        assert!(uses("while\n    let Some(x) = q.pop() {}", "while let"));
        assert!(uses("while  let Some(x) = q.pop() {}", "while let"));
        assert!(uses("while let Some(x) = q.pop() {}", "while  let"));
        assert!(!uses("whilelet", "while let"));
    }

    #[test]
    fn patterns_match_whole_words_only() {
        assert!(!uses("fn rematch() {}", "match"));
        assert!(!uses("assert!(matches!(x, Some(_)));", "match"));
        assert!(!uses("struct MyHashSetLike;", "HashSet"));
        assert!(!uses("let x = HashSet_1;", "HashSet"));
        assert!(uses("match x { _ => () }", "match"));
        assert!(uses("let y = match(x) { _ => () };", "match"));
        assert!(uses("let s: HashSet<String>;", "HashSet"));
        assert!(uses("fn rematch() {} match x {}", "match"));
    }

    #[test]
    fn patterns_ending_in_punctuation_need_no_boundary_there() {
        assert!(uses("let s = HashSet::new();", "HashSet::"));
        assert!(uses("x.ok_or(e)?", ".ok_or("));
    }

    #[test]
    fn unit_check_fails_when_there_are_no_tests() {
        let (status, output) = unit_verdict(true, true, &[], "");
        assert_eq!(status, Outcome::Failed);
        assert_eq!(
            output,
            "No unit tests found. Add a #[cfg(test)] mod tests with at least one #[test] to src/lib.rs."
        );
    }

    #[test]
    fn unit_check_fails_when_every_test_is_ignored() {
        let ignored = vec![TestResult {
            name: "tests::slow".into(),
            status: "ignored",
            output: None,
        }];
        let (status, output) = unit_verdict(true, true, &ignored, "");
        assert_eq!(status, Outcome::Failed);
        assert_eq!(
            output,
            "No unit tests found. Add a #[cfg(test)] mod tests with at least one #[test] to src/lib.rs."
        );
    }

    #[test]
    fn unit_check_is_a_build_error_when_nothing_ran() {
        let (status, output) = unit_verdict(false, false, &[], "error[E0308]: mismatched types");
        assert_eq!(status, Outcome::BuildError);
        assert!(output.contains("E0308"));
    }

    #[test]
    fn unit_check_passes_and_fails_with_the_tests() {
        let (_, tests) = parse_test_output(SAMPLE);
        assert_eq!(unit_verdict(false, true, &tests, "").0, Outcome::Failed);
        let passed = vec![TestResult {
            name: "tests::adds".into(),
            status: "passed",
            output: None,
        }];
        assert_eq!(unit_verdict(true, true, &passed, "").0, Outcome::Passed);
    }

    fn strings_of(args: &[String]) -> Vec<&str> {
        args.iter().map(String::as_str).collect()
    }

    #[test]
    fn a_test_check_builds_and_runs_its_target_with_its_features() {
        let [build, run] = test_commands(
            Under::Cargo,
            "stretch2_serde",
            Features::on(&strings(&["serde", "json"])),
        );
        assert_eq!(
            strings_of(&build),
            [
                "test",
                "--test",
                "stretch2_serde",
                "--features",
                "serde,json",
                "--no-run"
            ]
        );
        assert_eq!(
            strings_of(&run),
            [
                "test",
                "--test",
                "stretch2_serde",
                "--features",
                "serde,json",
                "--no-fail-fast"
            ]
        );
    }

    #[test]
    fn a_test_check_with_no_features_passes_no_features_flag() {
        let [build, run] = test_commands(Under::Cargo, "core", Features::default());
        assert_eq!(strings_of(&build), ["test", "--test", "core", "--no-run"]);
        assert_eq!(
            strings_of(&run),
            ["test", "--test", "core", "--no-fail-fast"]
        );
    }

    #[test]
    fn a_test_check_is_titled_with_its_features() {
        assert_eq!(tests_title(None, Features::default()), "Tests");
        assert_eq!(
            tests_title(Some("stretch2_serde"), Features::on(&strings(&["serde"]))),
            "Tests with the serde feature"
        );
        assert_eq!(
            tests_title(None, Features::on(&strings(&["serde", "json"]))),
            "Tests with the serde and json features"
        );
        assert_eq!(
            tests_title(None, Features::on(&strings(&["a", "b", "c"]))),
            "Tests with the a, b and c features"
        );
    }

    #[test]
    fn a_test_check_with_a_target_and_no_features_is_titled_with_its_file() {
        assert_eq!(
            tests_title(Some("card_text"), Features::default()),
            "Tests in tests/card_text.rs"
        );
    }

    fn result(name: &str, status: &'static str) -> TestResult {
        TestResult {
            name: name.into(),
            status,
            output: None,
        }
    }

    #[test]
    fn a_test_check_that_runs_no_tests_fails() {
        let none_ran = "No tests ran from tests/card_text.rs. Add at least one #[test]: an ignored test doesn't count.";
        assert_eq!(
            tests_verdict("card_text", true, &[]),
            (Outcome::Failed, Some(none_ran.to_string()))
        );
        assert_eq!(
            tests_verdict("card_text", true, &[result("slow", "ignored")]),
            (Outcome::Failed, Some(none_ran.to_string()))
        );
        assert_eq!(
            tests_verdict(
                "card_text",
                true,
                &[result("slow", "ignored"), result("shows", "passed")]
            ),
            (Outcome::Passed, None)
        );
        assert_eq!(
            tests_verdict(
                "card_text",
                false,
                &[result("shows", "passed"), result("hides", "failed")]
            ),
            (Outcome::Failed, None)
        );
        // A run that crashed before libtest reported anything keeps its own output.
        assert_eq!(
            tests_verdict("card_text", false, &[]),
            (Outcome::Failed, None)
        );
        assert_eq!(
            tests_verdict("card_text", false, &[result("slow", "ignored")]),
            (Outcome::Failed, None)
        );
    }

    #[test]
    fn a_baseline_counts_as_failing_only_when_a_test_failed_there() {
        assert!(failed_on_baseline(
            &[result("a", "passed"), result("b", "failed")],
            Ended::Normally
        ));
        assert!(failed_on_baseline(
            &[result("a", "not-run")],
            Ended::Normally
        ));
        assert!(!failed_on_baseline(&[], Ended::Normally));
        assert!(!failed_on_baseline(
            &[result("a", "ignored")],
            Ended::Normally
        ));
        assert!(!failed_on_baseline(
            &[result("a", "passed")],
            Ended::Normally
        ));
        // A test the binary died before reaching caught nothing.
        assert!(!failed_on_baseline(&[result("a", "not-run")], Ended::Died));
        assert!(failed_on_baseline(
            &[result("a", "failed"), result("b", "not-run")],
            Ended::Died
        ));
    }

    #[test]
    fn a_baseline_run_that_was_stopped_counts_as_failing_even_when_its_rows_look_complete() {
        // `a::works` passed and `b::works` hung: both are named `works` in the source, so the
        // passed row answers for both names and none is left as not run.
        let rows = rows_once_stopped(
            "running 2 tests\ntest a::works ... ok\n",
            &strings(&["works", "works"]),
        );
        assert!(rows.iter().all(|t| t.status == "passed"), "{rows:?}");
        assert!(!failed_on_baseline(&rows, Ended::Normally));
        assert!(failed_on_baseline(&rows, Ended::Stopped));
    }

    /// A crate in `dir` named `aborts`, with these test files.
    fn crate_with_tests(dir: &Path, files: &[(&str, &str)]) {
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("tests")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"aborts\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/lib.rs"), "pub fn one() -> u32 {\n    1\n}\n").unwrap();
        for (name, source) in files {
            std::fs::write(dir.join("tests").join(format!("{name}.rs")), source).unwrap();
        }
    }

    const ABORTS: &str =
        "#[test]\nfn fine() {}\n\n#[test]\nfn boom() {\n    std::process::abort();\n}\n";

    fn challenge_in(dir: &Path, stages: Vec<Stage>) -> Challenge {
        Challenge {
            id: "l8-aborts".into(),
            title: "Aborts".into(),
            level: 8,
            kind: crate::content::Kind::Write,
            summary: String::new(),
            estimate_minutes: 5,
            topics: Vec::new(),
            prerequisites: Vec::new(),
            order: 1,
            learner_adds: Vec::new(),
            intro: String::new(),
            stages,
            dir: dir.to_path_buf(),
            history: None,
            solution_history: None,
        }
    }

    #[tokio::test]
    async fn a_test_run_that_aborts_fails_with_its_output() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(&dir, &[("core", ABORTS)]);
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let names = strings(&["fine", "boom"]);
        let i = run_tests(
            &dir,
            &env,
            "core",
            Features::default(),
            Some(&names),
            "Tests".into(),
        )
        .await;
        assert_eq!(i.status, Outcome::Failed);
        assert!(i.output.contains("SIGABRT"), "{}", i.output);
    }

    #[test]
    fn a_check_runs_cargo_without_the_apps_git_variables() {
        // The variables go on a child process running the test below: this process's own
        // environment is shared by every test.
        let dir = tempfile::tempdir().unwrap();
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "checks::tests::git_variables_inner",
                "--ignored",
                "--nocapture",
            ])
            .env("RUSTY_GIT_VARIABLES", "1")
            .env("GIT_DIR", dir.path().join("elsewhere/.git"))
            .env("GIT_WORK_TREE", dir.path().join("elsewhere"))
            .env("GIT_INDEX_FILE", dir.path().join("elsewhere/index"))
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{text}");
        assert!(text.contains("1 passed"), "{text}");
    }

    /// Run only by `a_check_runs_cargo_without_the_apps_git_variables`, with `GIT_*` set.
    #[tokio::test]
    #[ignore = "run by a_check_runs_cargo_without_the_apps_git_variables"]
    async fn git_variables_inner() {
        if std::env::var_os("RUSTY_GIT_VARIABLES").is_none() {
            return;
        }
        assert!(
            std::env::var_os("GIT_DIR").is_some(),
            "the variables weren't set"
        );
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(
            &dir,
            &[(
                "core",
                "#[test]\nfn no_git_variables() {\n    let set: Vec<String> = std::env::vars().map(|(k, _)| k).filter(|k| k.starts_with(\"GIT_\")).collect();\n    assert!(set.is_empty(), \"{set:?}\");\n}\n",
            )],
        );
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let names = strings(&["no_git_variables"]);
        let i = run_tests(
            &dir,
            &env,
            "core",
            Features::default(),
            Some(&names),
            "Tests".into(),
        )
        .await;
        assert_eq!(i.status, Outcome::Passed, "{:?} {}", rows_of(&i), i.output);
    }

    /// The library's `look_up`, a C ABI function, panics on a phrase it doesn't have: a panic
    /// can't unwind out of it, so the test binary aborts.
    const PANICS_ACROSS_FFI: &str = "pub extern \"C\" fn look_up(n: u32) -> u32 {\n    let phrases = [1u32, 2, 3];\n    *phrases.get(n as usize).expect(\"no such phrase\")\n}\n";

    #[tokio::test]
    async fn a_test_binary_that_aborts_keeps_the_learners_panic_message_and_names_the_tests_with_no_result()
     {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(
            &dir,
            &[(
                "core",
                "#[test]\nfn a_finds_one() {\n    assert_eq!(aborts::look_up(0), 1);\n}\n\n#[test]\nfn b_missing() {\n    std::thread::sleep(std::time::Duration::from_millis(500));\n    println!(\"looking up phrase 9\");\n    aborts::look_up(9);\n}\n",
            )],
        );
        std::fs::write(dir.join("src/lib.rs"), PANICS_ACROSS_FFI).unwrap();
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let names = strings(&["a_finds_one", "b_missing"]);
        let i = run_tests(
            &dir,
            &env,
            "core",
            Features::default(),
            Some(&names),
            "Tests".into(),
        )
        .await;
        assert_eq!(i.status, Outcome::Failed);
        // The test that finished keeps its result; the one that aborted has none.
        assert_eq!(rows_of(&i), ["a_finds_one passed", "b_missing not-run"]);
        assert!(
            i.output
                .starts_with(&crashed_message(&strings(&["b_missing"]))),
            "{}",
            i.output
        );
        // The learner's own message, from stdout, before the abort's from stderr.
        let theirs = i.output.find("panicked at src/lib.rs:3:").expect(&i.output);
        assert!(
            i.output[theirs..].contains("no such phrase"),
            "{}",
            i.output
        );
        assert!(i.output.contains("looking up phrase 9"), "{}", i.output);
        let abort = i
            .output
            .find("panic in a function that cannot unwind")
            .expect(&i.output);
        assert!(theirs < abort, "{}", i.output);
    }

    #[tokio::test]
    async fn a_test_that_calls_abort_is_named_as_having_no_result() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(
            &dir,
            &[(
                "core",
                "#[test]\nfn a_says_hello() {\n    println!(\"hello\");\n}\n\n#[test]\nfn b_boom() {\n    std::thread::sleep(std::time::Duration::from_millis(500));\n    std::process::abort();\n}\n",
            )],
        );
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let names = strings(&["a_says_hello", "b_boom"]);
        let i = run_tests(
            &dir,
            &env,
            "core",
            Features::default(),
            Some(&names),
            "Tests".into(),
        )
        .await;
        assert_eq!(i.status, Outcome::Failed);
        assert_eq!(rows_of(&i), ["a_says_hello passed", "b_boom not-run"]);
        assert!(
            i.output
                .starts_with(&crashed_message(&strings(&["b_boom"]))),
            "{}",
            i.output
        );
        assert!(i.output.contains("SIGABRT"), "{}", i.output);
    }

    const EXITS_EARLY: &str = "#[test]\nfn a_first() {}\n\n#[test]\nfn b_exits() {\n    std::thread::sleep(std::time::Duration::from_millis(500));\n    std::process::exit(0);\n}\n\n#[test]\nfn c_last() {\n    std::thread::sleep(std::time::Duration::from_millis(2000));\n}\n";

    #[tokio::test]
    async fn a_test_that_exits_with_status_zero_fails_the_run_as_a_crash() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(&dir, &[("core", EXITS_EARLY)]);
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let names = strings(&["a_first", "b_exits", "c_last"]);
        let i = run_tests(
            &dir,
            &env,
            "core",
            Features::default(),
            Some(&names),
            "Tests".into(),
        )
        .await;
        assert_eq!(i.status, Outcome::Failed, "{}", i.output);
        assert_eq!(
            rows_of(&i),
            ["a_first passed", "b_exits not-run", "c_last not-run"]
        );
        assert!(
            i.output
                .starts_with(&crashed_message(&strings(&["b_exits", "c_last"]))),
            "{}",
            i.output
        );
    }

    #[tokio::test]
    async fn a_test_that_exits_with_status_zero_fails_under_miri_too() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(&dir, &[("core", EXITS_EARLY)]);
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        assert_miri_installed(&env).await;
        let stage = miri_stage(
            vec![CheckSpec::default_test(), miri_check()],
            &["a_first", "b_exits", "c_last"],
        );
        let challenge = challenge_in(&dir, vec![stage.clone()]);
        let alone = Stage {
            checks: vec![miri_check()],
            ..stage
        };
        let r = run_stage(&challenge, &alone, &dir, &dir, &env).await;
        let miri = &r.items[0];
        assert_eq!(miri.status, Outcome::Failed, "{}", miri.output);
        assert!(
            miri.output
                .starts_with("The test run stopped before it finished"),
            "{}",
            miri.output
        );
        assert!(
            miri.tests.iter().any(|t| t.status == "not-run"),
            "{:?}",
            miri.tests
        );
    }

    #[tokio::test]
    async fn a_summary_the_learner_printed_before_an_abort_does_not_pass_for_libtests() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(
            &dir,
            &[(
                "core",
                "#[test]\nfn a_finds_one() {\n    assert_eq!(aborts::look_up(0), 1);\n}\n\n#[test]\nfn b_missing() {\n    std::thread::sleep(std::time::Duration::from_millis(500));\n    println!(\"running the lookup\");\n    println!(\"test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\");\n    aborts::look_up(9);\n}\n",
            )],
        );
        std::fs::write(dir.join("src/lib.rs"), PANICS_ACROSS_FFI).unwrap();
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let names = strings(&["a_finds_one", "b_missing"]);
        let i = run_tests(
            &dir,
            &env,
            "core",
            Features::default(),
            Some(&names),
            "Tests".into(),
        )
        .await;
        assert_eq!(i.status, Outcome::Failed);
        assert_eq!(rows_of(&i), ["a_finds_one passed", "b_missing not-run"]);
        assert!(
            i.output
                .starts_with(&crashed_message(&strings(&["b_missing"]))),
            "{}",
            i.output
        );
        assert!(i.output.contains("running the lookup"), "{}", i.output);
        assert!(
            i.output.contains("panicked at src/lib.rs:3:"),
            "{}",
            i.output
        );
    }

    #[test]
    fn only_libtests_own_summary_says_the_run_finished() {
        let done = "\nrunning 2 tests\ntest a ... ok\ntest b ... FAILED\n\nfailures:\n\n---- b stdout ----\ntest result: ok. 9 passed; 0 failed; 0 ignored;\n\nfailures:\n    b\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n";
        assert!(libtest_finished(done));
        assert!(libtest_finished(
            "\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"
        ));
        // Died: the only summary is the learner's, and its counts aren't libtest's.
        assert!(!libtest_finished(
            "\nrunning 2 tests\ntest a ... ok\ntest result: ok. 9 passed; 0 failed; 0 ignored;\n"
        ));
        // A summary before the last verdict isn't the end of the run.
        assert!(!libtest_finished(
            "\nrunning 2 tests\ntest result: ok. 2 passed; 0 failed; 0 ignored;\ntest a ... ok\n"
        ));
        assert!(!libtest_finished("\nrunning 2 tests\ntest a ... ok\n"));
        assert!(!libtest_finished(""));
    }

    #[test]
    fn the_text_after_the_last_result_is_what_libtest_had_captured() {
        let stdout = "\nrunning 3 tests\ntest a ... ok\nlooking up phrase 9\n\nthread 'b' (1) panicked at src/ffi.rs:139:45:\nno such phrase\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n";
        assert_eq!(
            stdout_after_the_last_result(stdout),
            "looking up phrase 9\n\nthread 'b' (1) panicked at src/ffi.rs:139:45:\nno such phrase"
        );
        assert_eq!(
            stdout_after_the_last_result("\nrunning 1 test\noops\n"),
            "oops"
        );
        assert_eq!(
            stdout_after_the_last_result("running 1 test\ntest a ... ok\n"),
            ""
        );
        // The learner's own "running ..." line is theirs, not libtest's header.
        assert_eq!(
            stdout_after_the_last_result("\nrunning 1 test\nrunning the lookup\nboom\n"),
            "running the lookup\nboom"
        );
    }

    #[tokio::test]
    async fn a_regression_test_that_aborts_on_the_original_is_not_counted_as_failing_there() {
        let work = tempfile::tempdir().unwrap();
        let starter = work.path().join("starter");
        crate_with_tests(&starter, &[]);
        let dir = work.path().join("ws");
        crate_with_tests(&dir, &[("regression", ABORTS)]);
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let challenge = challenge_in(&starter, Vec::new());
        let rows = run_regression(&challenge, &starter, &dir, &env, "regression").await;
        assert_eq!(
            rows[0].title,
            "tests/regression.rs fails on the original code"
        );
        assert_eq!(rows[0].status, Outcome::Failed);
        assert!(rows[0].output.contains("SIGABRT"), "{}", rows[0].output);
    }

    async fn learner_target_rows(dir: &Path, env: &CheckEnv) -> (Outcome, String, Vec<String>) {
        let i = run_tests(
            dir,
            env,
            "card_text",
            Features::default(),
            None,
            tests_title(Some("card_text"), Features::default()),
        )
        .await;
        assert_eq!(i.title, "Tests in tests/card_text.rs");
        (
            i.status,
            i.output,
            i.tests
                .iter()
                .map(|t| format!("{} {}", t.name, t.status))
                .collect(),
        )
    }

    #[tokio::test]
    async fn a_test_file_the_learner_writes_is_run_once_it_exists() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"learner_tests\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            "pub fn stamps() -> u32 {\n    3\n}\n",
        )
        .unwrap();
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));

        let (status, output, tests) = learner_target_rows(&dir, &env).await;
        assert_eq!(status, Outcome::Failed);
        assert_eq!(
            output,
            "tests/card_text.rs doesn't exist yet. Create it and add at least one #[test]."
        );
        assert_eq!(tests, Vec::<String>::new());

        std::fs::create_dir_all(dir.join("tests")).unwrap();
        std::fs::write(dir.join("tests/card_text.rs"), "// to do\n").unwrap();
        let (status, output, tests) = learner_target_rows(&dir, &env).await;
        assert_eq!(status, Outcome::Failed);
        assert_eq!(
            output,
            "No tests ran from tests/card_text.rs. Add at least one #[test]: an ignored test doesn't count."
        );
        assert_eq!(tests, Vec::<String>::new());

        std::fs::write(
            dir.join("tests/card_text.rs"),
            "#[test]\nfn counts_stamps() {\n    assert_eq!(learner_tests::stamps(), 3);\n}\n\n#[test]\n#[ignore]\nfn slow() {}\n",
        )
        .unwrap();
        let (status, _, tests) = learner_target_rows(&dir, &env).await;
        assert_eq!(status, Outcome::Passed);
        assert_eq!(tests, ["counts_stamps passed", "slow ignored"]);
    }

    #[tokio::test]
    async fn a_stage_with_two_test_checks_shows_two_rows() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("tests")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"two_checks\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[features]\nserde = []\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            "pub fn serde_on() -> bool {\n    cfg!(feature = \"serde\")\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("tests/core.rs"),
            "#[test]\nfn off_by_default() {\n    assert!(!two_checks::serde_on());\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("tests/stretch2_serde.rs"),
            "#[test]\nfn on_with_the_feature() {\n    assert!(two_checks::serde_on());\n}\n",
        )
        .unwrap();
        let stage = Stage {
            id: "core".into(),
            title: "Core".into(),
            checks: vec![
                CheckSpec::Test {
                    target: None,
                    features: Vec::new(),
                    no_default_features: false,
                },
                CheckSpec::Test {
                    target: Some("stretch2_serde".into()),
                    features: strings(&["serde"]),
                    no_default_features: false,
                },
            ],
            brief: String::new(),
            hints: Vec::new(),
            walkthrough: String::new(),
            test_names: [
                ("core".to_string(), strings(&["off_by_default"])),
                (
                    "stretch2_serde".to_string(),
                    strings(&["on_with_the_feature"]),
                ),
            ]
            .into(),
        };
        let challenge = Challenge {
            id: "l8-two-checks".into(),
            title: "Two checks".into(),
            level: 8,
            kind: crate::content::Kind::Write,
            summary: String::new(),
            estimate_minutes: 5,
            topics: Vec::new(),
            prerequisites: Vec::new(),
            order: 1,
            learner_adds: Vec::new(),
            intro: String::new(),
            stages: vec![stage.clone()],
            dir: dir.clone(),
            history: None,
            solution_history: None,
        };
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let r = run_stage(&challenge, &stage, &dir, &dir, &env).await;
        let rows: Vec<(&str, Outcome, Vec<&str>)> = r
            .items
            .iter()
            .map(|i| {
                (
                    i.title.as_str(),
                    i.status,
                    i.tests.iter().map(|t| t.name.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                ("Tests", Outcome::Passed, vec!["off_by_default"]),
                (
                    "Tests with the serde feature",
                    Outcome::Passed,
                    vec!["on_with_the_feature"]
                ),
            ]
        );
    }

    #[test]
    fn a_stopped_run_says_what_usually_hangs_and_names_what_had_not_finished() {
        assert_eq!(
            stopped_message(Duration::from_secs(30), &strings(&["stuck", "also_stuck"])),
            "The tests were stopped after 30 seconds. Something never finished: a loop with no way out, or code waiting for a message, a lock or a wake-up that never comes.\n\nThese hadn't finished: stuck, also_stuck."
        );
        assert_eq!(
            stopped_message(Duration::from_secs(30), &[]),
            "The tests were stopped after 30 seconds. Something never finished: a loop with no way out, or code waiting for a message, a lock or a wake-up that never comes."
        );
    }

    #[test]
    fn a_stopped_run_keeps_the_tests_that_finished_and_lists_the_rest_as_not_run() {
        let so_far =
            "\nrunning 4 tests\ntest quick ... ok\ntest wrong ... FAILED\ntest slow ... ignored\n";
        let rows: Vec<String> = rows_once_stopped(
            so_far,
            &strings(&["quick", "stuck", "wrong", "slow", "queued"]),
        )
        .iter()
        .map(|t| format!("{} {}", t.name, t.status))
        .collect();
        assert_eq!(
            rows,
            [
                "quick passed",
                "wrong failed",
                "slow ignored",
                "stuck not-run",
                "queued not-run"
            ]
        );
        // A test in a module is reported with its path, and still matches its expected name.
        let rows = rows_once_stopped(
            "running 1 test\ntest inner::quick ... ok\n",
            &strings(&["quick"]),
        );
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].status, "passed");
        // Nothing reported yet: every expected test is not run.
        let rows = rows_once_stopped("", &strings(&["a", "b"]));
        assert!(rows.iter().all(|t| t.status == "not-run"));
    }

    #[cfg(unix)]
    fn pid_in(file: &Path) -> i32 {
        std::fs::read_to_string(file)
            .unwrap()
            .trim()
            .parse()
            .unwrap()
    }

    /// Wait up to five seconds for a process to be gone: not running, and not left as a zombie.
    #[cfg(unix)]
    async fn gone(pid: i32) -> bool {
        let pid = rustix::process::Pid::from_raw(pid).unwrap();
        for _ in 0..50 {
            if rustix::process::test_kill_process(pid).is_err() {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        false
    }

    /// On Linux, become the parent of orphans the way the engine is when it runs as PID 1 in the
    /// container, so a test sees whether the engine reaps them.
    #[cfg(unix)]
    fn adopt_orphans() {
        #[cfg(target_os = "linux")]
        rustix::process::set_child_subreaper(Some(rustix::process::getpid())).unwrap();
    }

    #[cfg(unix)]
    fn stuck_test(pid_file: &Path) -> String {
        format!(
            "    #[test]\n    fn quick() {{}}\n\n    #[test]\n    fn stuck() {{\n        std::fs::write({:?}, std::process::id().to_string()).unwrap();\n        println!(\"waiting for a message that never comes\");\n        loop {{\n            std::thread::park();\n        }}\n    }}\n",
            pid_file.display().to_string()
        )
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_test_run_that_hangs_is_stopped_with_the_results_so_far_and_leaves_nothing_running() {
        adopt_orphans();
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        let pid_file = work.path().join("stuck.pid");
        let source = stuck_test(&pid_file).replace("\n    ", "\n");
        crate_with_tests(&dir, &[("core", source.trim_start())]);
        let env = CheckEnv {
            test_timeout: Duration::from_secs(5),
            ..CheckEnv::new(work.path().join("target"), work.path().join("scratch"))
        };
        let names = strings(&["quick", "stuck"]);
        let i = run_tests(
            &dir,
            &env,
            "core",
            Features::default(),
            Some(&names),
            "Tests".into(),
        )
        .await;
        assert_eq!(i.status, Outcome::Failed);
        let rows: Vec<String> = i
            .tests
            .iter()
            .map(|t| format!("{} {}", t.name, t.status))
            .collect();
        assert_eq!(rows, ["quick passed", "stuck not-run"]);
        assert!(
            i.output.starts_with(&stopped_message(
                Duration::from_secs(5),
                &strings(&["stuck"])
            )),
            "{}",
            i.output
        );
        assert!(
            gone(pid_in(&pid_file)).await,
            "the test binary is still there"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn unit_tests_that_hang_are_stopped_with_the_results_so_far_and_leave_nothing_running() {
        adopt_orphans();
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        let pid_file = work.path().join("stuck.pid");
        crate_with_tests(&dir, &[]);
        std::fs::write(
            dir.join("src/lib.rs"),
            format!(
                "pub fn one() -> u32 {{\n    1\n}}\n\n#[cfg(test)]\nmod tests {{\n{}}}\n",
                stuck_test(&pid_file)
            ),
        )
        .unwrap();
        let env = CheckEnv {
            test_timeout: Duration::from_secs(5),
            ..CheckEnv::new(work.path().join("target"), work.path().join("scratch"))
        };
        let i = run_unit(&dir, &env).await;
        assert_eq!(i.status, Outcome::Failed);
        let rows: Vec<String> = i
            .tests
            .iter()
            .map(|t| format!("{} {}", t.name, t.status))
            .collect();
        assert_eq!(rows, ["tests::quick passed"]);
        assert!(
            i.output
                .starts_with(&stopped_message(Duration::from_secs(5), &[])),
            "{}",
            i.output
        );
        assert!(
            gone(pid_in(&pid_file)).await,
            "the test binary is still there"
        );
    }

    /// A passing test that leaves two processes running: one in cargo's group, which the check
    /// stops, and one in a group of its own, which keeps cargo's output pipes open long after
    /// the tests finish and mustn't hold the check up.
    #[cfg(unix)]
    #[tokio::test]
    async fn processes_a_passing_test_leaves_behind_neither_stay_nor_hold_up_the_check() {
        adopt_orphans();
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        let stray_file = work.path().join("stray.pid");
        let left_file = work.path().join("left.pid");
        let source = format!(
            "use std::os::unix::process::CommandExt;\n\n#[test]\nfn leaves_two_behind() {{\n    let stray = std::process::Command::new(\"sleep\")\n        .arg(\"600\")\n        .process_group(0)\n        .spawn()\n        .unwrap();\n    std::fs::write({:?}, stray.id().to_string()).unwrap();\n    let left = std::process::Command::new(\"sleep\").arg(\"600\").spawn().unwrap();\n    std::fs::write({:?}, left.id().to_string()).unwrap();\n}}\n",
            stray_file.display().to_string(),
            left_file.display().to_string()
        );
        crate_with_tests(&dir, &[("core", &source)]);
        let env = CheckEnv {
            test_timeout: Duration::from_secs(20),
            ..CheckEnv::new(work.path().join("target"), work.path().join("scratch"))
        };
        let names = strings(&["leaves_two_behind"]);
        let i = run_tests(
            &dir,
            &env,
            "core",
            Features::default(),
            Some(&names),
            "Tests".into(),
        )
        .await;
        let stray = rustix::process::Pid::from_raw(pid_in(&stray_file)).unwrap();
        let _ = rustix::process::kill_process(stray, rustix::process::Signal::KILL);
        assert_eq!(i.status, Outcome::Passed, "{:?} {}", rows_of(&i), i.output);
        assert!(
            gone(pid_in(&left_file)).await,
            "the process left in cargo's group is still there"
        );
    }

    #[cfg(unix)]
    fn lines_of(text: &str, line: &str) -> usize {
        text.lines().filter(|l| *l == line).count()
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn megabytes_on_both_pipes_at_once_are_all_kept() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        // Written past libtest's capture, a line at a time to each pipe in turn: an engine that
        // read one pipe to the end before the other would never finish.
        let source = "use std::io::Write;\n\n#[test]\nfn writes_a_lot() {\n    let line = format!(\"{}\\n\", \"x\".repeat(1023));\n    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());\n    for _ in 0..3072 {\n        out.write_all(line.as_bytes()).unwrap();\n        err.write_all(line.as_bytes()).unwrap();\n    }\n    out.write_all(b\"end of stdout\\n\").unwrap();\n    err.write_all(b\"end of stderr\\n\").unwrap();\n}\n";
        crate_with_tests(&dir, &[("core", source)]);
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let ran = cargo(
            &dir,
            &env,
            &["test", "--test", "core"],
            Duration::from_secs(120),
        )
        .await;
        assert!(ran.success && !ran.timed_out, "{}", ran.stderr);
        let line = "x".repeat(1023);
        assert_eq!(lines_of(&ran.stdout, &line), 3072);
        assert_eq!(lines_of(&ran.stderr, &line), 3072);
        assert!(ran.stdout.contains("end of stdout\n"));
        assert!(ran.stderr.contains("end of stderr\n"));
        assert!(ran.stdout.contains("test result: ok. 1 passed"));
        assert!(!ran.stdout.contains("cut here") && !ran.stderr.contains("cut here"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn output_past_the_limit_is_cut_in_the_middle_and_the_summary_survives() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        let source = "use std::io::Write;\n\n#[test]\nfn writes_too_much() {\n    let line = format!(\"{}\\n\", \"y\".repeat(1023));\n    let mut out = std::io::stdout();\n    for _ in 0..20_480 {\n        out.write_all(line.as_bytes()).unwrap();\n    }\n}\n";
        crate_with_tests(&dir, &[("core", source)]);
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let ran = cargo(
            &dir,
            &env,
            &["test", "--test", "core"],
            Duration::from_secs(120),
        )
        .await;
        assert!(ran.success, "{}", ran.stderr);
        assert!(ran.stdout.len() <= KEEP_HEAD + KEEP_TAIL + 100);
        assert!(ran.stdout.contains(" bytes of output were cut here]\n"));
        assert!(
            ran.stdout.starts_with("\nrunning 1 test\n"),
            "{:?}",
            &ran.stdout[..40]
        );
        let (tests_ran, tests) = parse_test_output(&ran.stdout);
        assert!(tests_ran);
        assert_eq!(tests.len(), 1);
        assert_eq!(tests[0].status, "passed");
        assert!(ran.stdout.contains("test result: ok. 1 passed"));
    }

    #[test]
    fn kept_output_keeps_the_start_and_the_end_on_whole_lines() {
        let mut kept = Kept::new(10, 10);
        kept.push(b"one\ntwo\nthr");
        assert_eq!(kept.text(), "one\ntwo\nthr");
        kept.push(b"ee\nfour\nfive\nsix\nseven\neight\n");
        // 40 bytes in, "one\ntwo\nth" and "ven\neight\n" kept, then trimmed to whole lines.
        assert_eq!(
            kept.text(),
            "one\ntwo\n[26 bytes of output were cut here]\neight\n"
        );
        // One write bigger than everything kept.
        let mut kept = Kept::new(4, 4);
        kept.push(b"ab\ncdefghijklmnop\nqr\n");
        assert_eq!(kept.text(), "ab\n[15 bytes of output were cut here]\nqr\n");
        // The kept tail starts exactly on a line: that line stays.
        let mut kept = Kept::new(4, 4);
        kept.push(b"aaa\nbbb\nccc\nddd\n");
        assert_eq!(kept.text(), "aaa\n[8 bytes of output were cut here]\nddd\n");
        // The same, a line at a time.
        let mut kept = Kept::new(4, 4);
        for line in [b"aaa\n", b"bbb\n", b"ccc\n", b"ddd\n"] {
            kept.push(line);
        }
        assert_eq!(kept.text(), "aaa\n[8 bytes of output were cut here]\nddd\n");
    }

    /// Run in a process of its own by `a_signal_to_the_engine_stops_its_running_checks`: the
    /// engine's signal handling, with a check whose test hangs.
    #[cfg(unix)]
    #[tokio::test]
    #[ignore = "started by a_signal_to_the_engine_stops_its_running_checks"]
    async fn hangs_until_signalled() {
        use tokio::signal::unix::SignalKind;
        let Ok(work) = std::env::var("RUSTY_TEST_SIGNAL_WORK") else {
            return;
        };
        let work = PathBuf::from(work);
        exit_on(&[
            SignalKind::interrupt(),
            SignalKind::terminate(),
            SignalKind::hangup(),
        ])
        .unwrap();
        let env = CheckEnv {
            test_timeout: Duration::from_secs(120),
            ..CheckEnv::new(work.join("target"), work.join("scratch"))
        };
        let names = strings(&["quick", "stuck"]);
        let i = run_tests(
            &work.join("crate"),
            &env,
            "core",
            Features::default(),
            Some(&names),
            "Tests".into(),
        )
        .await;
        panic!("the check finished without a signal: {}", i.output);
    }

    /// Wait up to five seconds for a process to be gone, reaping it if it ended up this
    /// process's child (on Linux, once another test has made this process a subreaper).
    #[cfg(unix)]
    async fn gone_reaping_if_ours(pid: i32) -> bool {
        let pid = rustix::process::Pid::from_raw(pid).unwrap();
        for _ in 0..50 {
            let _ = rustix::process::waitpid(Some(pid), rustix::process::WaitOptions::NOHANG);
            if rustix::process::test_kill_process(pid).is_err() {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        false
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_signal_to_the_engine_stops_its_running_checks() {
        use rustix::process::Signal;
        // Where no init reaps orphans (a container running the tests as PID 1), the killed test
        // binary must be reaped here, as the engine would reap it as PID 1.
        adopt_orphans();
        let work = tempfile::tempdir().unwrap();
        let pid_file = work.path().join("stuck.pid");
        let source = stuck_test(&pid_file).replace("\n    ", "\n");
        crate_with_tests(&work.path().join("crate"), &[("core", source.trim_start())]);
        for (signal, number) in [(Signal::INT, 2), (Signal::TERM, 15), (Signal::HUP, 1)] {
            let (mut engine, stuck) = start_a_hung_check(work.path(), false).await;
            let engine_pid = i32::try_from(engine.id().unwrap()).unwrap();
            rustix::process::kill_process(
                rustix::process::Pid::from_raw(engine_pid).unwrap(),
                signal,
            )
            .unwrap();
            let status = tokio::time::timeout(Duration::from_secs(20), engine.wait())
                .await
                .expect("the engine didn't exit on the signal")
                .unwrap();
            assert_eq!(status.code(), Some(128 + number), "{signal:?}");
            assert!(
                gone_reaping_if_ours(stuck).await,
                "after {signal:?} the hung test binary is still there"
            );
        }
        // Started with SIGHUP ignored, as under `nohup`: a hang-up changes nothing.
        let (mut engine, stuck) = start_a_hung_check(work.path(), true).await;
        let engine_pid =
            rustix::process::Pid::from_raw(i32::try_from(engine.id().unwrap()).unwrap()).unwrap();
        rustix::process::kill_process(engine_pid, Signal::HUP).unwrap();
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert!(
            engine.try_wait().unwrap().is_none(),
            "an ignored SIGHUP stopped the engine"
        );
        rustix::process::kill_process(engine_pid, Signal::TERM).unwrap();
        let status = tokio::time::timeout(Duration::from_secs(20), engine.wait())
            .await
            .expect("the engine didn't exit on SIGTERM")
            .unwrap();
        assert_eq!(status.code(), Some(143));
        assert!(
            gone_reaping_if_ours(stuck).await,
            "the hung test binary is still there"
        );
    }

    /// Start `hangs_until_signalled` in a process of its own, with SIGHUP ignored or not, and
    /// wait until its hung test binary is running: the engine and the binary's pid.
    #[cfg(unix)]
    async fn start_a_hung_check(work: &Path, ignore_hangup: bool) -> (tokio::process::Child, i32) {
        let pid_file = work.join("stuck.pid");
        let _ = std::fs::remove_file(&pid_file);
        let trap = if ignore_hangup { "trap '' HUP; " } else { "" };
        // The shell sets the disposition, then becomes the test binary, keeping its pid.
        let mut engine = tokio::process::Command::new("sh");
        engine
            .arg("-c")
            .arg(format!("{trap}exec \"$0\" \"$@\""))
            .arg(std::env::current_exe().unwrap())
            .args([
                "checks::tests::hangs_until_signalled",
                "--exact",
                "--ignored",
                "--test-threads=1",
            ])
            .env("RUSTY_TEST_SIGNAL_WORK", work)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        let engine = engine.spawn().unwrap();
        // The test binary is running once it has written its pid (the first time round
        // includes the build).
        for _ in 0..1200 {
            if std::fs::read_to_string(&pid_file).is_ok_and(|p| !p.is_empty()) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        (engine, pid_in(&pid_file))
    }

    #[test]
    fn parses_libtest_output() {
        let (ran, tests) = parse_test_output(SAMPLE);
        assert!(ran);
        assert_eq!(tests.len(), 3);
        assert_eq!(tests[0].status, "passed");
        assert_eq!(tests[1].status, "failed");
        assert_eq!(tests[2].status, "ignored");
        let out = tests[1].output.as_deref().unwrap();
        assert!(out.contains("left: 3"));
        assert!(!out.contains("RUST_BACKTRACE"));
    }

    #[test]
    fn no_running_line_means_build_error() {
        let (ran, tests) = parse_test_output("");
        assert!(!ran);
        assert!(tests.is_empty());
    }

    #[test]
    fn the_pinned_miri_toolchain_is_a_dated_nightly() {
        let pinned = pinned_miri_toolchain();
        let date = pinned.strip_prefix("nightly-").unwrap_or_default();
        assert_eq!(date.len(), "2026-12-23".len(), "{pinned}");
        assert!(
            date.chars().all(|c| c.is_ascii_digit() || c == '-'),
            "{pinned}"
        );
        assert_eq!(CheckEnv::new("t".into(), "s".into()).miri_toolchain, pinned);
        assert_eq!(
            first_setting("# a comment\n\n  nightly-2026-01-02  \nnightly-2026-01-03\n"),
            "nightly-2026-01-02"
        );
    }

    /// A library with a function that reads one element past the end of an array. The ordinary
    /// test of it passes; only Miri sees the undefined behaviour.
    const READS_PAST_THE_END: &str = "pub fn one() -> u32 {\n    1\n}\n\n/// The last of three, plus nothing.\npub fn third(xs: &[u32; 3]) -> u32 {\n    let p = xs.as_ptr();\n    // SAFETY: none: this reads one past the end of the array.\n    let past = unsafe { p.add(3).read() };\n    std::hint::black_box(past);\n    xs[2]\n}\n";

    const UB_TESTS: &str = "#[test]\nfn a_first() {\n    assert_eq!(aborts::one(), 1);\n}\n\n#[test]\nfn b_reads() {\n    assert_eq!(aborts::third(&[1, 2, 3]), 3);\n}\n\n#[test]\nfn c_last() {\n    assert_eq!(aborts::one(), 1);\n}\n";

    fn miri_stage(checks: Vec<CheckSpec>, names: &[&str]) -> Stage {
        Stage {
            id: "core".into(),
            title: "Core".into(),
            checks,
            brief: String::new(),
            hints: Vec::new(),
            walkthrough: String::new(),
            test_names: [("core".to_string(), strings(names))].into(),
        }
    }

    fn miri_check() -> CheckSpec {
        CheckSpec::Miri {
            target: None,
            features: Vec::new(),
            no_default_features: false,
            starter_fails: false,
        }
    }

    fn rows_of(item: &CheckItem) -> Vec<String> {
        item.tests
            .iter()
            .map(|t| format!("{} {}", t.name, t.status))
            .collect()
    }

    /// The tests that run Miri for real need the pinned nightly; `scripts/check.sh` and CI
    /// install it.
    async fn assert_miri_installed(env: &CheckEnv) {
        let work = tempfile::tempdir().unwrap();
        assert_eq!(
            miri_missing(work.path(), env).await,
            None,
            "these tests need Miri: rustup toolchain install {} --profile minimal --component miri,rust-src",
            env.miri_toolchain
        );
    }

    #[tokio::test]
    async fn a_miri_check_runs_the_stage_tests_under_miri_and_passes_when_there_is_no_ub() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        let names = ["fine", "also_fine"];
        crate_with_tests(
            &dir,
            &[(
                "core",
                "#[test]\nfn fine() {\n    assert_eq!(aborts::one(), 1);\n}\n\n#[test]\nfn also_fine() {\n    let v: Vec<u32> = (0..10).collect();\n    assert_eq!(v.iter().sum::<u32>(), 45);\n}\n",
            )],
        );
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        assert_miri_installed(&env).await;
        let stage = miri_stage(vec![CheckSpec::default_test(), miri_check()], &names);
        let challenge = challenge_in(&dir, vec![stage.clone()]);
        let r = run_stage(&challenge, &stage, &dir, &dir, &env).await;
        assert_eq!(r.status, Outcome::Passed, "{:#?}", r.items);
        let miri = &r.items[1];
        assert_eq!(
            (miri.kind, miri.title.as_str()),
            ("miri", "Tests under Miri")
        );
        assert_eq!(rows_of(miri), ["fine passed", "also_fine passed"]);
    }

    #[tokio::test]
    async fn a_miri_check_fails_with_miris_report_where_the_ordinary_tests_pass() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(&dir, &[("core", UB_TESTS)]);
        std::fs::write(dir.join("src/lib.rs"), READS_PAST_THE_END).unwrap();
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        assert_miri_installed(&env).await;
        let stage = miri_stage(
            vec![CheckSpec::default_test(), miri_check()],
            &["a_first", "b_reads", "c_last"],
        );
        let challenge = challenge_in(&dir, vec![stage.clone()]);
        let r = run_stage(&challenge, &stage, &dir, &dir, &env).await;
        assert_eq!(r.items[0].status, Outcome::Passed, "{}", r.items[0].output);
        assert_eq!(r.status, Outcome::Failed);
        let miri = &r.items[1];
        assert_eq!(miri.status, Outcome::Failed);
        // Miri stops the test binary at the undefined behaviour: the test it was in fails, and
        // the ones after it never ran.
        assert_eq!(
            rows_of(miri),
            ["a_first passed", "b_reads failed", "c_last not-run"]
        );
        assert!(
            miri.output.starts_with("error: Undefined Behavior: "),
            "{}",
            miri.output
        );
        assert!(miri.output.contains("src/lib.rs:9:"), "{}", miri.output);
        assert!(!miri.output.contains("to rerun pass"), "{}", miri.output);
        let report = miri.tests[1].output.as_deref().unwrap_or_default();
        assert!(report.contains("Undefined Behavior"), "{report}");
    }

    #[tokio::test]
    async fn a_miri_check_is_skipped_with_the_install_command_when_the_toolchain_is_missing() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(&dir, &[("core", UB_TESTS)]);
        std::fs::write(dir.join("src/lib.rs"), READS_PAST_THE_END).unwrap();
        let env = CheckEnv {
            miri_toolchain: "nightly-1999-01-01".into(),
            ..CheckEnv::new(work.path().join("target"), work.path().join("scratch"))
        };
        let stage = miri_stage(
            vec![CheckSpec::default_test(), miri_check(), CheckSpec::Clippy],
            &["a_first", "b_reads", "c_last"],
        );
        let challenge = challenge_in(&dir, vec![stage.clone()]);
        let r = run_stage(&challenge, &stage, &dir, &dir, &env).await;
        let miri = &r.items[1];
        assert_eq!(miri.status, Outcome::Skipped);
        assert!(miri.tests.is_empty());
        assert!(
            miri.output.contains(
                "rustup toolchain install nightly-1999-01-01 --profile minimal --component miri,rust-src"
            ),
            "{}",
            miri.output
        );
        // A skipped check doesn't hold up clippy, and doesn't fail the stage.
        assert_eq!(r.items[2].status, Outcome::Passed, "{}", r.items[2].output);
        assert_eq!(r.status, Outcome::Passed);
    }

    /// rustup's home for this machine, so a test can give cargo an empty home and still find the
    /// installed toolchains.
    fn rustup_home() -> String {
        std::env::var("RUSTUP_HOME")
            .unwrap_or_else(|_| format!("{}/.rustup", std::env::var("HOME").expect("HOME is set")))
    }

    #[tokio::test]
    async fn a_miri_check_is_skipped_when_miri_cannot_build_its_standard_library() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(&dir, &[("core", UB_TESTS)]);
        std::fs::write(dir.join("src/lib.rs"), READS_PAST_THE_END).unwrap();
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        assert_miri_installed(&env).await;
        // A first run offline: an empty home, so no standard library built for Miri and no crates
        // cached to build one from.
        let home = work.path().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let home = home.display().to_string();
        let env = CheckEnv {
            cargo_env: vec![
                ("RUSTUP_HOME".into(), rustup_home()),
                ("HOME".into(), home.clone()),
                ("CARGO_HOME".into(), format!("{home}/.cargo")),
                ("XDG_CACHE_HOME".into(), format!("{home}/.cache")),
                ("CARGO_NET_OFFLINE".into(), "true".into()),
            ],
            ..env
        };
        let stage = miri_stage(
            vec![CheckSpec::default_test(), miri_check()],
            &["a_first", "b_reads", "c_last"],
        );
        let challenge = challenge_in(&dir, vec![stage.clone()]);
        let r = run_stage(&challenge, &stage, &dir, &dir, &env).await;
        assert_eq!(r.items[0].status, Outcome::Passed, "{}", r.items[0].output);
        let miri = &r.items[1];
        assert_eq!(miri.status, Outcome::Skipped, "{}", miri.output);
        assert!(miri.tests.is_empty());
        assert!(
            miri.output.starts_with(
                "Miri didn't run: it couldn't build its own copy of the standard library"
            ),
            "{}",
            miri.output
        );
        assert!(
            miri.output
                .contains(&format!("cargo +{} miri setup", env.miri_toolchain)),
            "{}",
            miri.output
        );
        assert!(
            miri.output.contains("failed to build sysroot"),
            "{}",
            miri.output
        );
        assert_eq!(r.status, Outcome::Passed);
    }

    #[test]
    fn a_sysroot_holds_a_standard_library_only_with_libstd_for_the_target() {
        let root = tempfile::tempdir().unwrap();
        assert!(!holds_std_for(root.path(), "aarch64-unknown-linux-gnu"));
        let lib = root
            .path()
            .join("lib/rustlib/aarch64-unknown-linux-gnu/lib");
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(lib.join("libcore-1234.rlib"), "").unwrap();
        assert!(!holds_std_for(root.path(), "aarch64-unknown-linux-gnu"));
        std::fs::write(lib.join("libstd-903b7247582105d9.rlib"), "").unwrap();
        assert!(holds_std_for(root.path(), "aarch64-unknown-linux-gnu"));
        assert!(!holds_std_for(root.path(), "x86_64-unknown-linux-gnu"));
    }

    #[tokio::test]
    async fn a_miri_sysroot_with_no_standard_library_in_it_skips_the_check() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(&dir, &[("core", UB_TESTS)]);
        std::fs::write(dir.join("src/lib.rs"), READS_PAST_THE_END).unwrap();
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        assert_miri_installed(&env).await;
        let empty = work.path().join("empty-sysroot");
        std::fs::create_dir_all(&empty).unwrap();
        let env = CheckEnv {
            cargo_env: vec![("MIRI_SYSROOT".into(), empty.display().to_string())],
            ..env
        };
        let stage = miri_stage(
            vec![CheckSpec::default_test(), miri_check()],
            &["a_first", "b_reads", "c_last"],
        );
        let challenge = challenge_in(&dir, vec![stage.clone()]);
        let r = run_stage(&challenge, &stage, &dir, &dir, &env).await;
        let miri = &r.items[1];
        assert_eq!(miri.status, Outcome::Skipped, "{}", miri.output);
        assert!(
            miri.output
                .contains("which doesn't hold a standard library for Miri"),
            "{}",
            miri.output
        );
        assert_eq!(r.status, Outcome::Passed);
    }

    #[tokio::test]
    async fn a_miri_sysroot_that_holds_one_is_used_without_the_library_source() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(&dir, &[("core", UB_TESTS)]);
        std::fs::write(dir.join("src/lib.rs"), READS_PAST_THE_END).unwrap();
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        assert_miri_installed(&env).await;
        // The sysroot cargo-miri built for this machine, named the way the image names its own.
        let printed = std::process::Command::new("cargo")
            .arg(format!("+{}", env.miri_toolchain))
            .args(["miri", "setup", "--print-sysroot"])
            .output()
            .unwrap();
        assert!(printed.status.success());
        let sysroot = String::from_utf8_lossy(&printed.stdout).trim().to_string();
        let env = CheckEnv {
            cargo_env: vec![("MIRI_SYSROOT".into(), sysroot)],
            ..env
        };
        let stage = miri_stage(
            vec![CheckSpec::default_test(), miri_check()],
            &["a_first", "b_reads", "c_last"],
        );
        let challenge = challenge_in(&dir, vec![stage.clone()]);
        let r = run_stage(&challenge, &stage, &dir, &dir, &env).await;
        let miri = &r.items[1];
        assert_eq!(miri.status, Outcome::Failed, "{}", miri.output);
        assert!(
            miri.output.contains("Undefined Behavior"),
            "{}",
            miri.output
        );
    }

    #[test]
    fn only_a_failed_sysroot_build_counts_as_miri_being_unable_to_set_up() {
        assert!(miri_setup_failed(
            "Preparing a sysroot for Miri (target: aarch64-unknown-linux-gnu)... fatal error: failed to build sysroot: detected a concurrent sysroot build with different settings"
        ));
        assert!(!miri_setup_failed(
            "error[E0658]: use of unstable library feature"
        ));
        // Only cargo-miri's own line counts, not the words in someone else's output.
        assert!(!miri_setup_failed(
            "thread 'x' panicked: failed to build sysroot\nPreparing a sysroot for Miri (target: x)... done"
        ));
    }

    #[tokio::test]
    async fn a_miri_build_error_after_a_stable_build_says_it_is_the_nightly() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(&dir, &[("core", "#[test]\nfn fine() {}\n")]);
        // Builds on stable; a compile_error! that only Miri's build sees stands in for a change
        // only the nightly has, so the Miri build fails while the ordinary one passes.
        std::fs::write(
            dir.join("src/lib.rs"),
            "#[cfg(not(miri))]\npub fn one() -> u32 {\n    1\n}\n\n#[cfg(miri)]\ncompile_error!(\"only under Miri\");\n",
        )
        .unwrap();
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        assert_miri_installed(&env).await;
        let stage = miri_stage(vec![CheckSpec::default_test(), miri_check()], &["fine"]);
        let challenge = challenge_in(&dir, vec![stage.clone()]);
        let r = run_stage(&challenge, &stage, &dir, &dir, &env).await;
        assert_eq!(r.items[0].status, Outcome::Passed, "{}", r.items[0].output);
        let miri = &r.items[1];
        assert_eq!(miri.status, Outcome::BuildError);
        assert!(
            miri.output.starts_with(&format!(
                "This builds with the stable toolchain but not with {}, which Miri needs.",
                env.miri_toolchain
            )),
            "{}",
            miri.output
        );
        assert!(miri.output.contains("only under Miri"), "{}", miri.output);
    }

    #[test]
    fn a_skipped_check_neither_fails_a_stage_nor_passes_one_alone() {
        use Outcome::{BuildError, Failed, Passed, Skipped};
        assert_eq!(combine([Passed, Skipped].into_iter()), Passed);
        assert_eq!(combine([Failed, Skipped].into_iter()), Failed);
        assert_eq!(combine([Skipped, BuildError].into_iter()), BuildError);
        assert_eq!(combine([Skipped].into_iter()), Failed);
        assert_eq!(combine([Skipped, Skipped].into_iter()), Failed);
        // No checks at all is what it always was.
        assert_eq!(combine(std::iter::empty()), Passed);
    }

    #[test]
    fn a_stopped_miri_run_says_miri_is_slow() {
        assert_eq!(
            miri_stopped_message(Duration::from_secs(300), &strings(&["spins"])),
            "Miri was stopped after 300 seconds. Miri runs code far more slowly than a normal test run, so a test with long loops or thousands of allocations can take minutes under it. If the stage's other tests finish quickly, that is more likely than a hang: keep what the tests do under Miri small.\n\nThese hadn't finished: spins."
        );
    }

    #[test]
    fn a_miri_check_is_titled_like_a_test_check() {
        assert_eq!(miri_title(None, Features::default()), "Tests under Miri");
        assert_eq!(
            miri_title(Some("ub"), Features::default()),
            "Tests in tests/ub.rs under Miri"
        );
        assert_eq!(
            miri_title(None, Features::on(&strings(&["serde"]))),
            "Tests with the serde feature under Miri"
        );
    }

    #[test]
    fn a_miri_check_builds_and_runs_with_the_pinned_toolchain() {
        let [build, run] = test_commands(Under::Miri, "core", Features::on(&strings(&["x"])));
        assert_eq!(
            strings_of(&build),
            [
                "miri",
                "test",
                "--test",
                "core",
                "--features",
                "x",
                "--no-run"
            ]
        );
        assert_eq!(
            strings_of(&run),
            [
                "miri",
                "test",
                "--test",
                "core",
                "--features",
                "x",
                "--no-fail-fast"
            ]
        );
    }

    #[test]
    fn a_test_check_with_no_default_features_turns_them_off_for_the_build_and_the_run() {
        let off = Features {
            on: &strings(&["json"]),
            no_default: true,
        };
        let [build, run] = test_commands(Under::Cargo, "core", off);
        assert_eq!(
            strings_of(&build),
            [
                "test",
                "--test",
                "core",
                "--no-default-features",
                "--features",
                "json",
                "--no-run"
            ]
        );
        assert_eq!(
            strings_of(&run),
            [
                "test",
                "--test",
                "core",
                "--no-default-features",
                "--features",
                "json",
                "--no-fail-fast"
            ]
        );
        let [build, _] = test_commands(
            Under::Miri,
            "core",
            Features {
                on: &[],
                no_default: true,
            },
        );
        assert_eq!(
            strings_of(&build),
            [
                "miri",
                "test",
                "--test",
                "core",
                "--no-default-features",
                "--no-run"
            ]
        );
    }

    #[test]
    fn a_test_check_with_no_default_features_says_so_in_its_title() {
        fn off(on: &[String]) -> Features<'_> {
            Features {
                on,
                no_default: true,
            }
        }
        assert_eq!(
            tests_title(Some("nodefault"), off(&[])),
            "Tests with no default features"
        );
        assert_eq!(
            tests_title(None, off(&strings(&["serde"]))),
            "Tests with no default features and the serde feature"
        );
        assert_eq!(
            tests_title(None, off(&strings(&["serde", "json"]))),
            "Tests with no default features and the serde and json features"
        );
        assert_eq!(
            miri_title(None, off(&[])),
            "Tests with no default features under Miri"
        );
    }

    #[tokio::test]
    async fn a_test_check_with_no_default_features_runs_without_them() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(
            &dir,
            &[(
                "core",
                "#[test]\nfn built_without_the_default_features() {\n    assert!(!cfg!(feature = \"loud\"), \"the default features are on\");\n}\n",
            )],
        );
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"aborts\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[features]\ndefault = [\"loud\"]\nloud = []\n",
        )
        .unwrap();
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let check = |no_default_features| CheckSpec::Test {
            target: None,
            features: Vec::new(),
            no_default_features,
        };
        let stage = miri_stage(
            vec![check(true), check(false)],
            &["built_without_the_default_features"],
        );
        let challenge = challenge_in(&dir, vec![stage.clone()]);
        let r = run_stage(&challenge, &stage, &dir, &dir, &env).await;
        assert_eq!(r.items[0].title, "Tests with no default features");
        assert_eq!(r.items[0].status, Outcome::Passed, "{}", r.items[0].output);
        assert_eq!(r.items[1].status, Outcome::Failed);
    }

    /// A workspace whose root package, `app`, depends on `vendor/dep` with this licence. Both
    /// are path crates, so cargo-deny needs no network.
    fn deny_workspace(dir: &Path, dep_licence: &str, deny_toml: Option<&str>) {
        crate_with_tests(dir, &[("core", "#[test]\nfn fine() {}\n")]);
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"aborts\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT\"\n\n[dependencies]\ndep = { path = \"vendor/dep\" }\n\n[workspace]\nexclude = [\"vendor\"]\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("vendor/dep/src")).unwrap();
        std::fs::write(dir.join("vendor/dep/src/lib.rs"), "").unwrap();
        std::fs::write(
            dir.join("vendor/dep/Cargo.toml"),
            format!(
                "[package]\nname = \"dep\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"{dep_licence}\"\n"
            ),
        )
        .unwrap();
        if let Some(text) = deny_toml {
            std::fs::write(dir.join("deny.toml"), text).unwrap();
        }
    }

    const ONLY_MIT: &str = "[licenses]\nallow = [\"MIT\"]\n";

    fn deny_check() -> CheckSpec {
        CheckSpec::Deny {
            checks: strings(&["licenses", "bans", "sources"]),
        }
    }

    /// The tests that run cargo-deny for real need it installed; `scripts/check.sh` and CI
    /// install it.
    async fn assert_deny_installed(env: &CheckEnv) {
        let work = tempfile::tempdir().unwrap();
        assert_eq!(
            deny_missing(work.path(), env).await,
            None,
            "these tests need cargo-deny: cargo install --locked cargo-deny@{}",
            pinned_cargo_deny()
        );
    }

    async fn deny_stage_in(dir: &Path, env: &CheckEnv) -> StageResult {
        let stage = miri_stage(vec![CheckSpec::default_test(), deny_check()], &["fine"]);
        let challenge = challenge_in(dir, vec![stage.clone()]);
        run_stage(&challenge, &stage, dir, dir, env).await
    }

    #[test]
    fn a_deny_check_runs_the_checks_it_names_offline_with_the_workspaces_deny_toml() {
        assert_eq!(
            deny_args("deny", &strings(&["licenses", "bans", "sources"])),
            [
                "deny",
                "--offline",
                "--config",
                "deny.toml",
                "check",
                "licenses",
                "bans",
                "sources"
            ]
        );
        assert_eq!(
            deny_args("deny", &strings(&["bans"])),
            [
                "deny",
                "--offline",
                "--config",
                "deny.toml",
                "check",
                "bans"
            ]
        );
    }

    #[tokio::test]
    async fn a_deny_check_passes_when_the_workspace_keeps_to_its_deny_toml() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        deny_workspace(&dir, "MIT", Some(ONLY_MIT));
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        assert_deny_installed(&env).await;
        let r = deny_stage_in(&dir, &env).await;
        let deny = &r.items[1];
        assert_eq!(
            (deny.kind, deny.title.as_str()),
            ("deny", "cargo deny check licenses bans sources")
        );
        assert_eq!(deny.status, Outcome::Passed, "{}", deny.output);
        assert_eq!(r.status, Outcome::Passed);
    }

    #[tokio::test]
    async fn a_deny_check_fails_with_cargo_denys_report() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        deny_workspace(&dir, "GPL-3.0-only", Some(ONLY_MIT));
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        assert_deny_installed(&env).await;
        let r = deny_stage_in(&dir, &env).await;
        let deny = &r.items[1];
        assert_eq!(deny.status, Outcome::Failed);
        assert_eq!(r.status, Outcome::Failed);
        assert!(
            deny.output
                .starts_with("error[rejected]: failed to satisfy license requirements"),
            "{}",
            deny.output
        );
        assert!(
            deny.output.contains("bans ok, licenses FAILED, sources ok"),
            "{}",
            deny.output
        );
        // Paths in the report are the workspace's own, as the learner sees them.
        assert!(
            deny.output.contains("─ vendor/dep/Cargo.toml:5:"),
            "{}",
            deny.output
        );
        assert!(
            !deny.output.contains(&*dir.to_string_lossy()),
            "{}",
            deny.output
        );
    }

    #[tokio::test]
    async fn a_deny_check_with_no_deny_toml_fails_saying_so() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        deny_workspace(&dir, "MIT", None);
        let env = CheckEnv::new(work.path().join("target"), work.path().join("scratch"));
        let r = deny_stage_in(&dir, &env).await;
        let deny = &r.items[1];
        assert_eq!(deny.status, Outcome::Failed);
        assert_eq!(deny.output, NO_DENY_TOML);
    }

    #[tokio::test]
    async fn a_deny_check_is_skipped_with_the_install_command_when_cargo_deny_is_missing() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        deny_workspace(&dir, "GPL-3.0-only", Some(ONLY_MIT));
        let env = CheckEnv {
            deny_subcommand: "deny-not-installed-here".into(),
            ..CheckEnv::new(work.path().join("target"), work.path().join("scratch"))
        };
        let r = deny_stage_in(&dir, &env).await;
        let deny = &r.items[1];
        assert_eq!(deny.status, Outcome::Skipped, "{}", deny.output);
        assert!(deny.tests.is_empty());
        assert!(
            deny.output.contains(&format!(
                "cargo install --locked cargo-deny@{}",
                pinned_cargo_deny()
            )),
            "{}",
            deny.output
        );
        // A skipped check doesn't fail the stage: its tests decide it.
        assert_eq!(r.status, Outcome::Passed);
    }

    #[test]
    fn the_pinned_cargo_deny_is_a_release_version() {
        let pinned = pinned_cargo_deny();
        let parts: Vec<&str> = pinned.split('.').collect();
        assert_eq!(parts.len(), 3, "{pinned}");
        assert!(parts.iter().all(|p| p.parse::<u32>().is_ok()), "{pinned}");
    }

    #[test]
    fn a_source_check_on_deny_toml_matches_text_with_hash_comments_kept() {
        let deny_toml = "[licenses]\n# GPL-3.0-only is not allowed here\nallow = [\"MIT\"]\n";
        let forbids = strings(&["GPL-3.0-only"]);
        // A `#` comment isn't removed, so a forbidden licence named in one still counts.
        let (status, _) = source_verdict("deny.toml", Some(deny_toml), &[], &forbids);
        assert_eq!(status, Outcome::Failed);
        let without = "[licenses]\nallow = [\"MIT\"]\n";
        let (status, _) = source_verdict("deny.toml", Some(without), &[], &forbids);
        assert_eq!(status, Outcome::Passed);
        // A needed entry is matched as text: other spacing is other text.
        let needs = strings(&["allow = [\"MIT\"]"]);
        let (status, _) = source_verdict("deny.toml", Some("allow=[\"MIT\"]"), &needs, &[]);
        assert_eq!(status, Outcome::Failed);
    }

    #[tokio::test]
    async fn miri_tests_that_run_too_long_are_stopped_with_the_results_so_far() {
        let work = tempfile::tempdir().unwrap();
        let dir = work.path().join("crate");
        crate_with_tests(
            &dir,
            &[(
                "core",
                "#[test]\nfn a_quick() {}\n\n#[test]\nfn b_spins() {\n    loop {\n        std::hint::spin_loop();\n    }\n}\n",
            )],
        );
        let env = CheckEnv {
            miri_timeout: Duration::from_secs(10),
            ..CheckEnv::new(work.path().join("target"), work.path().join("scratch"))
        };
        assert_miri_installed(&env).await;
        let stage = miri_stage(vec![miri_check()], &["a_quick", "b_spins"]);
        let challenge = challenge_in(&dir, vec![stage.clone()]);
        let r = run_stage(&challenge, &stage, &dir, &dir, &env).await;
        let miri = &r.items[0];
        assert_eq!(miri.status, Outcome::Failed);
        assert_eq!(rows_of(miri), ["a_quick passed", "b_spins not-run"]);
        assert!(
            miri.output.starts_with(&miri_stopped_message(
                Duration::from_secs(10),
                &strings(&["b_spins"])
            )),
            "{}",
            miri.output
        );
    }
}
