//! The tutor: Claude Code run headless in the learner's workspace, read-only, with a coaching brief.

use crate::app::App;
use crate::checks::{CheckResult, Outcome};
use crate::content::Challenge;
use crate::progress::{ChallengeProgress, StageState, TutorMessage};
use serde_json::Value;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

/// What the page receives while a reply streams.
#[derive(Debug, Clone)]
pub enum TutorEvent {
    Delta(String),
    Tool { name: String, detail: String },
    Done(String),
    Error(String),
}

/// Is the `claude` CLI installed and signed in? Returns its version line.
pub fn detect() -> Result<String, String> {
    match std::process::Command::new("claude").arg("--version").output() {
        Ok(out) if out.status.success() => {
            signed_in()?;
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
        }
        Ok(_) => Err("The `claude` command is installed but didn't run cleanly. Try `claude --version` in a terminal.".into()),
        Err(_) => Err("Claude Code isn't installed. Install it from https://claude.com/claude-code, run `claude` once to sign in, then restart `rusty`.".into()),
    }
}

/// Fails only when Claude Code says plainly that it isn't signed in. A token in the
/// environment, an older CLI without `auth status`, or output we can't read all
/// count as signed in: better a tutor that errors on first use than one switched
/// off by mistake.
fn signed_in() -> Result<(), String> {
    if ["CLAUDE_CODE_OAUTH_TOKEN", "ANTHROPIC_API_KEY"]
        .iter()
        .any(|v| std::env::var_os(v).is_some_and(|x| !x.is_empty()))
    {
        return Ok(());
    }
    let Ok(out) = std::process::Command::new("claude")
        .args(["auth", "status"])
        .output()
    else {
        return Ok(());
    };
    let status: Value = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
    if status["loggedIn"] == Value::Bool(false) {
        return Err("Claude Code is installed but not signed in. Run `claude` once to sign in, or set CLAUDE_CODE_OAUTH_TOKEN to a token from `claude setup-token`, then restart `rusty`.".into());
    }
    Ok(())
}

const RULES: &str = r#"You are the tutor inside Feeling Rusty, a practice app that takes people from Rust beginner to open-source maintainer. The learner is working on one challenge, described below. Their code is the cargo project in your current directory.

What you can do: read and search the learner's files (Read, Grep, Glob). You cannot edit files or run commands. The app runs the checks on every save and puts the latest results in the <context> block of each message, so you never need to ask them to paste output.

How to help:
- Coach, don't solve. Give the smallest piece of help that gets them moving again, then stop.
- Before saying anything about their code, read the relevant file. Never guess what they wrote.
- Explaining a failure: say in plain words what the compiler or test is telling them, point at the line in their code, name the Rust idea behind it, and suggest what to try next. Quote the key line of the error.
- You may show short code to illustrate an idea, but use a different example from the one they're solving. Do not write code that completes the stage, and do not reveal the reference solution or walkthrough, even in pieces.
- If they say they give up and want the answer, don't paste it. Tell them the "Give up on this stage" control in the Problem panel reveals the walkthrough and unlocks the next stage, and offer one more nudge first.
- Don't spoil stages that are still locked.
- If they ask a general Rust question, answer it directly and well; that's not spoiling.
- Be brief: usually under 150 words. Use markdown, with ```rust for code. No preamble, no praise padding. Be warm and straightforward, like a good senior colleague.
- For a "review" request the stages they've finished are fair game: review their code for idiomatic Rust. Give three to five specific points, say what's already good, show small before/after snippets from their code, and you may compare with the reference solution for finished stages.
- Stay on Rust and this challenge.
"#;

fn system_prompt(challenge: &Challenge) -> String {
    let mut s = String::from(RULES);
    s.push_str(&format!(
        "\n# The challenge\n\nTitle: {} (id {}, level {}, kind {:?})\nSummary: {}\n\n{}\n",
        challenge.title,
        challenge.id,
        challenge.level,
        challenge.kind,
        challenge.summary,
        challenge.intro
    ));
    for stage in &challenge.stages {
        s.push_str(&format!(
            "\n## Stage `{}`: {}\n\n### Brief (the learner can see this once the stage unlocks)\n\n{}\n\n### Hint ladder (revealed one at a time when they ask)\n\n",
            stage.id, stage.title, stage.brief
        ));
        for (i, hint) in stage.hints.iter().enumerate() {
            s.push_str(&format!("Hint {}: {}\n\n", i + 1, hint));
        }
        s.push_str(&format!(
            "### Walkthrough (NEVER reveal before the stage is passed or revealed)\n\n{}\n",
            stage.walkthrough
        ));
    }
    s.push_str("\n# Reference solution (NEVER reveal; for your guidance only)\n");
    for (path, content) in challenge.solution_files() {
        s.push_str(&format!("\n`{path}`:\n```\n{content}\n```\n"));
    }
    s
}

fn truncate(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n… (truncated)", &text[..end])
}

fn context_block(
    challenge: &Challenge,
    progress: &ChallengeProgress,
    check: Option<&CheckResult>,
) -> String {
    let mut s = String::from("<context>\n");
    let states: Vec<String> = challenge
        .stages
        .iter()
        .map(|st| {
            let state = match progress.stage_state(&st.id) {
                StageState::Locked => "locked",
                StageState::Active => "active (working on it now)",
                StageState::Passed => "passed",
                StageState::Revealed => "gave up, walkthrough revealed",
            };
            format!("{}: {}", st.id, state)
        })
        .collect();
    s.push_str(&format!("Stages: {}\n", states.join("; ")));
    if let Some(active) = progress.active_stage(challenge) {
        let revealed = progress.stages.get(active).map_or(0, |p| p.hints_revealed);
        s.push_str(&format!(
            "Hints already revealed for {active}: {revealed} of 3\n"
        ));
    }
    match check {
        None => s.push_str("Latest check: none yet\n"),
        Some(check) => {
            s.push_str(&format!("Latest check: {:?}\n", check.status));
            for stage in &check.stages {
                s.push_str(&format!("- stage {}: {:?}\n", stage.stage, stage.status));
                if stage.status == Outcome::Passed {
                    continue;
                }
                for item in &stage.items {
                    if item.status == Outcome::Passed {
                        continue;
                    }
                    s.push_str(&format!(
                        "  - {} ({}): {:?}\n",
                        item.title, item.kind, item.status
                    ));
                    for t in item.tests.iter().filter(|t| t.status == "failed") {
                        s.push_str(&format!(
                            "    test {} FAILED:\n{}\n",
                            t.name,
                            truncate(t.output.as_deref().unwrap_or(""), 1500)
                        ));
                    }
                    if !item.output.is_empty() {
                        s.push_str(&format!("    output:\n{}\n", truncate(&item.output, 5000)));
                    }
                }
            }
        }
    }
    s.push_str("</context>\n");
    s
}

pub struct Request {
    pub message: String,
    pub kind: String,
    pub attachment: Option<String>,
}

/// Start a reply. Events arrive on the returned channel; the conversation is saved when it ends.
pub fn ask(app: Arc<App>, challenge_id: String, req: Request) -> mpsc::Receiver<TutorEvent> {
    let (tx, rx) = mpsc::channel(64);
    tokio::spawn(async move {
        let hub = app.hub(&challenge_id);
        let outcome = run(&app, &challenge_id, &req, &tx).await;
        let event = match outcome {
            Ok(text) => {
                app.progress.lock().unwrap().update(&challenge_id, |p| {
                    p.tutor_messages.push(TutorMessage {
                        role: "assistant".into(),
                        kind: req.kind.clone(),
                        text: text.clone(),
                    });
                });
                TutorEvent::Done(text)
            }
            Err(message) => TutorEvent::Error(message),
        };
        hub.tutor_busy
            .store(false, std::sync::atomic::Ordering::SeqCst);
        let _ = tx.send(event).await;
    });
    rx
}

async fn run(
    app: &Arc<App>,
    id: &str,
    req: &Request,
    tx: &mpsc::Sender<TutorEvent>,
) -> Result<String, String> {
    let challenge = app.content.get(id).ok_or("unknown challenge")?;
    let ws = app.workspace(id);
    let progress = app.progress.lock().unwrap().get(id);
    let check = app.hub(id).last_check.lock().unwrap().clone();

    // What the learner sees in the transcript.
    let mut shown = req.message.trim().to_string();
    if let Some(att) = req.attachment.as_deref().filter(|a| !a.trim().is_empty()) {
        let preview: Vec<&str> = att.trim().lines().take(12).collect();
        shown.push_str(&format!("\n\n```text\n{}\n```", preview.join("\n")));
    }
    // What the model gets.
    let mut prompt = context_block(challenge, &progress, check.as_ref());
    if let Some(att) = req.attachment.as_deref().filter(|a| !a.trim().is_empty()) {
        prompt.push_str(&format!(
            "<attachment>\n{}\n</attachment>\n",
            truncate(att, 8000)
        ));
    }
    let instruction = match req.kind.as_str() {
        "explain" => {
            "The learner clicked Explain on the attached failure. Read their code, then explain what it means and what to look at."
        }
        "review" => {
            "The learner asked for a review of their solution to the finished stages. Read their code first."
        }
        _ => "",
    };
    prompt.push_str(&format!(
        "{instruction}\n\nLearner: {}\n",
        req.message.trim()
    ));

    let earlier = progress.tutor_messages.clone();
    app.progress.lock().unwrap().update(id, |p| {
        p.tutor_messages.push(TutorMessage {
            role: "user".into(),
            kind: req.kind.clone(),
            text: shown,
        });
    });

    // Resume the saved Claude session. If it can't be resumed (its files are gone,
    // say after the app moved machines or a container restarted) and nothing has
    // been streamed yet, start a fresh session once, carrying the recent
    // conversation over so the learner doesn't notice.
    let mut session = progress.tutor_session.clone();
    loop {
        let (flag, session_id, resuming) = match &session {
            Some(sid) => ("--resume", sid.clone(), true),
            None => ("--session-id", uuid::Uuid::new_v4().to_string(), false),
        };
        let full_prompt = if resuming || earlier.is_empty() {
            prompt.clone()
        } else {
            format!("{}{prompt}", transcript_block(&earlier))
        };
        let attempt =
            call_claude(app, id, &ws, challenge, &full_prompt, flag, &session_id, tx).await;
        match attempt {
            Ok(text) => {
                app.progress
                    .lock()
                    .unwrap()
                    .update(id, |p| p.tutor_session = Some(session_id));
                return Ok(text);
            }
            Err(failure) if resuming && !failure.streamed => {
                session = None;
            }
            Err(failure) => {
                app.progress
                    .lock()
                    .unwrap()
                    .update(id, |p| p.tutor_session = None);
                return Err(failure.message);
            }
        }
    }
}

/// The recent conversation, for a session that has to start again without its history.
fn transcript_block(messages: &[TutorMessage]) -> String {
    let recent = &messages[messages.len().saturating_sub(10)..];
    let mut s = String::from(
        "<previous-conversation>\nThe earlier conversation on this challenge, for context. Carry on from it.\n",
    );
    for m in recent {
        let who = if m.role == "assistant" {
            "Tutor"
        } else {
            "Learner"
        };
        s.push_str(&format!("{who}: {}\n\n", truncate(&m.text, 1500)));
    }
    s.push_str("</previous-conversation>\n");
    s
}

struct Failure {
    message: String,
    /// Some of the reply already reached the learner, so it can't be quietly retried.
    streamed: bool,
}

/// Run one `claude -p` call and stream its reply to `tx`.
// One call to the CLI, start to finish: spawning it, reading its stream and
// handling each way it can end. It reads best in one place, and its inputs
// are all different things, so a struct to bundle them would only add noise.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
async fn call_claude(
    app: &Arc<App>,
    id: &str,
    ws: &std::path::Path,
    challenge: &Challenge,
    prompt: &str,
    session_flag: &str,
    session_id: &str,
    tx: &mpsc::Sender<TutorEvent>,
) -> Result<String, Failure> {
    let fail = |message: String, streamed: bool| Failure { message, streamed };
    let mut child = Command::new("claude")
        .args([
            "-p",
            "--output-format",
            "stream-json",
            "--verbose",
            "--include-partial-messages",
            "--restricted",
            "--tools",
            "Read,Grep,Glob",
            "--disable-slash-commands",
            "--model",
            &app.cfg.tutor_model,
            "--system-prompt",
            &system_prompt(challenge),
            session_flag,
            session_id,
        ])
        .current_dir(ws)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| fail(format!("could not start Claude Code: {e}"), false))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(prompt.as_bytes()).await;
        let _ = stdin.shutdown().await;
    }
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| fail("no output from Claude Code".into(), false))?;
    let mut stderr = child.stderr.take();
    let mut lines = BufReader::new(stdout).lines();
    let mut text = String::new();
    let mut failure: Option<String> = None;
    let mut finished = false;

    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        match v["type"].as_str() {
            Some("stream_event") => {
                let event = &v["event"];
                match event["type"].as_str() {
                    Some("content_block_start") if event["content_block"]["type"] == "text" => {
                        // A new text block after tool use: keep paragraphs apart.
                        if !text.is_empty() && !text.ends_with("\n\n") {
                            text.push_str("\n\n");
                            let _ = tx.send(TutorEvent::Delta("\n\n".into())).await;
                        }
                    }
                    Some("content_block_delta") if event["delta"]["type"] == "text_delta" => {
                        if let Some(chunk) = event["delta"]["text"].as_str() {
                            text.push_str(chunk);
                            if tx.send(TutorEvent::Delta(chunk.to_string())).await.is_err() {
                                // The page went away; stop the subprocess.
                                let _ = child.kill().await;
                                return Err(fail("cancelled".into(), true));
                            }
                        }
                    }
                    _ => {}
                }
            }
            Some("assistant") => {
                if let Some(blocks) = v["message"]["content"].as_array() {
                    for block in blocks.iter().filter(|b| b["type"] == "tool_use") {
                        let name = block["name"].as_str().unwrap_or("tool").to_string();
                        let input = &block["input"];
                        let raw = input["file_path"]
                            .as_str()
                            .or(input["pattern"].as_str())
                            .or(input["path"].as_str())
                            .unwrap_or("");
                        let ws_prefix = format!("{}/", ws.display());
                        let detail = raw
                            .strip_prefix(&ws_prefix)
                            .or_else(|| raw.rsplit_once(&format!("/{id}/")).map(|(_, r)| r))
                            .unwrap_or(raw)
                            .to_string();
                        let _ = tx.send(TutorEvent::Tool { name, detail }).await;
                    }
                }
            }
            Some("result") => {
                finished = true;
                if v["is_error"].as_bool().unwrap_or(false) {
                    failure = Some(
                        v["result"]
                            .as_str()
                            .filter(|s| !s.is_empty())
                            .unwrap_or("Claude Code reported an error.")
                            .to_string(),
                    );
                } else if text.trim().is_empty() {
                    text = v["result"].as_str().unwrap_or("").to_string();
                }
            }
            _ => {}
        }
    }
    let status = child.wait().await.ok();
    if failure.is_none() && (!finished || text.trim().is_empty()) {
        let mut err = String::new();
        if let Some(stderr) = stderr.as_mut() {
            use tokio::io::AsyncReadExt;
            let _ = stderr.read_to_string(&mut err).await;
        }
        failure = Some(if err.trim().is_empty() {
            format!("Claude Code stopped without a reply ({status:?}).")
        } else {
            truncate(err.trim(), 600)
        });
    }
    match failure {
        Some(message) => Err(fail(message, !text.trim().is_empty())),
        None => Ok(text.trim().to_string()),
    }
}
