//! The HTTP API (see docs/api.md) and static file serving for the web UI.

use crate::app::{App, Event, request_check};
use crate::content::Challenge;
use crate::progress::{ChallengeProgress, StageState};
use crate::tutor::{self, TutorEvent};
use crate::workspace::{self, CreateError};
use axum::extract::{Path as AxPath, Query, State};
use axum::http::{StatusCode, Uri, header};
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::stream::Stream;
use serde::Deserialize;
use serde_json::{Value, json};
use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[derive(rust_embed::RustEmbed)]
#[folder = "$CARGO_MANIFEST_DIR/../../web/dist"]
struct WebAssets;

type Shared = Arc<App>;

pub struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

impl<E: Into<anyhow::Error>> From<E> for ApiError {
    fn from(e: E) -> Self {
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, format!("{:#}", e.into()))
    }
}

fn not_found(what: &str) -> ApiError {
    ApiError(StatusCode::NOT_FOUND, format!("{what} not found"))
}

fn bad(msg: &str) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg.to_string())
}

fn conflict(msg: impl Into<String>) -> ApiError {
    ApiError(StatusCode::CONFLICT, msg.into())
}

type ApiResult<T> = Result<T, ApiError>;

pub fn router(app: Shared) -> Router {
    let api = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/state", get(get_state))
        .route("/challenges/{id}", get(get_challenge))
        .route("/challenges/{id}/start", post(start))
        .route("/challenges/{id}/reset", post(reset))
        .route("/challenges/{id}/check", post(check))
        .route("/challenges/{id}/hint", post(hint))
        .route("/challenges/{id}/give-up", post(give_up))
        .route("/challenges/{id}/open", post(open_editor))
        .route("/challenges/{id}/heartbeat", post(heartbeat))
        .route("/challenges/{id}/files", get(files))
        .route(
            "/challenges/{id}/file",
            get(read_file).put(write_file).post(create_file),
        )
        .route("/challenges/{id}/events", get(events))
        .route(
            "/challenges/{id}/tutor",
            get(tutor_history).post(tutor_ask).delete(tutor_clear),
        )
        .fallback(|| async { not_found("endpoint") });
    Router::new()
        .nest("/api", api)
        .fallback(static_file)
        .with_state(app)
}

fn level_open(app: &App, level: u32) -> bool {
    app.cfg.all_levels || app.content.level_info(level).ready
}

fn find<'a>(app: &'a App, id: &str) -> ApiResult<&'a Challenge> {
    let c = app.content.get(id).ok_or_else(|| not_found("challenge"))?;
    if !level_open(app, c.level) {
        return Err(ApiError(
            StatusCode::NOT_FOUND,
            format!(
                "Level {} isn't finished yet, so its challenges aren't open.",
                c.level
            ),
        ));
    }
    Ok(c)
}

/// Whether "Open in VS Code" can work: the `code` command is on this machine's PATH.
/// It isn't in a container, so the button is hidden there.
fn editor_on_path() -> bool {
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|dir| {
            dir.join("code").is_file()
                || dir.join("code.cmd").is_file()
                || dir.join("code.exe").is_file()
        })
    })
}

/// Further reading for the challenge's topics, in the order the challenge lists them.
fn library(app: &App, c: &Challenge) -> Vec<Value> {
    c.topics
        .iter()
        .filter_map(|id| app.content.topics.iter().find(|t| &t.id == id))
        .filter(|t| !t.links.is_empty())
        .map(|t| {
            json!({
                "id": t.id,
                "title": t.title.as_deref().unwrap_or(&t.id),
                "links": t.links,
            })
        })
        .collect()
}

fn summary(c: &Challenge, p: &ChallengeProgress) -> Value {
    json!({
        "id": c.id,
        "title": c.title,
        "level": c.level,
        "kind": c.kind,
        "summary": c.summary,
        "estimate_minutes": c.estimate_minutes,
        "topics": c.topics,
        "status": p.status(c),
        "stages_total": c.stages.len(),
        "stages_done": p.stages_done(c),
    })
}

fn detail(app: &App, c: &Challenge) -> Value {
    let p = app.progress.lock().unwrap().get(&c.id);
    let ws = app.workspace(&c.id);
    let started = p.started() && ws.exists();
    let stages: Vec<Value> = c
        .stages
        .iter()
        .map(|s| {
            let state = if started {
                p.stage_state(&s.id)
            } else {
                StageState::Locked
            };
            let revealed = p.stages.get(&s.id).map_or(0, |sp| sp.hints_revealed);
            json!({
                "id": s.id,
                "title": s.title,
                "state": state,
                "brief": (state != StageState::Locked).then_some(&s.brief),
                "hints_total": s.hints.len(),
                "hints": s.hints.iter().take(revealed).collect::<Vec<_>>(),
                "walkthrough": state.is_done().then_some(&s.walkthrough),
            })
        })
        .collect();
    let all_done = started && !c.stages.is_empty() && p.stages_done(c) == c.stages.len();
    let solution = all_done.then(|| {
        c.solution_files()
            .into_iter()
            .map(|(path, content)| json!({ "path": path, "content": content }))
            .collect::<Vec<_>>()
    });
    let mut v = summary(c, &p);
    let extra = json!({
        "prerequisites": c.prerequisites,
        "library": library(app, c),
        "can_open_editor": editor_on_path(),
        "intro": c.intro,
        "started": started,
        "workspace": started.then(|| ws.display().to_string()),
        "stages": stages,
        "solution": solution,
        "check": *app.hub(&c.id).last_check.lock().unwrap(),
        "elapsed_seconds": p.elapsed_seconds,
    });
    v.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    v
}

async fn get_state(State(app): State<Shared>) -> Json<Value> {
    let store = app.progress.lock().unwrap();
    let mut levels: Vec<Value> = Vec::new();
    let mut level_numbers: Vec<u32> = app.content.levels.iter().map(|l| l.level).collect();
    for c in &app.content.challenges {
        if !level_numbers.contains(&c.level) {
            level_numbers.push(c.level);
        }
    }
    level_numbers.sort_unstable();
    let mut in_progress = None;
    let mut first_new = None;
    for n in level_numbers {
        let info = app.content.level_info(n);
        let open = level_open(&app, n);
        let mut cards = Vec::new();
        for c in app.content.challenges.iter().filter(|c| c.level == n) {
            let p = store.get(&c.id);
            match p.status(c) {
                "started" if open && in_progress.is_none() => in_progress = Some(c.id.clone()),
                "new" if open && first_new.is_none() => first_new = Some(c.id.clone()),
                _ => {}
            }
            cards.push(summary(c, &p));
        }
        levels.push(json!({
            "level": info.level,
            "title": info.title,
            "description": info.description,
            "available": open,
            "challenges": cards,
        }));
    }
    Json(json!({
        "levels": levels,
        "suggested": in_progress.or(first_new),
        "tutor": { "available": app.tutor.available, "reason": (!app.tutor.available).then_some(&app.tutor.detail) },
        "cargo": { "available": app.cargo.available, "version": app.cargo.detail },
        "workspace_root": app.cfg.workspace_root.display().to_string(),
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

async fn get_challenge(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
) -> ApiResult<Json<Value>> {
    let c = find(&app, &id)?;
    Ok(Json(detail(&app, c)))
}

async fn start(State(app): State<Shared>, AxPath(id): AxPath<String>) -> ApiResult<Json<Value>> {
    let c = find(&app, &id)?;
    app.start(c)?;
    request_check(&app, &id);
    Ok(Json(detail(&app, c)))
}

async fn reset(State(app): State<Shared>, AxPath(id): AxPath<String>) -> ApiResult<Json<Value>> {
    let c = find(&app, &id)?;
    app.reset(c)?;
    request_check(&app, &id);
    Ok(Json(detail(&app, c)))
}

async fn check(State(app): State<Shared>, AxPath(id): AxPath<String>) -> ApiResult<StatusCode> {
    find(&app, &id)?;
    request_check(&app, &id);
    Ok(StatusCode::ACCEPTED)
}

#[derive(Deserialize)]
struct StageBody {
    stage: String,
}

async fn hint(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
    Json(body): Json<StageBody>,
) -> ApiResult<Json<Value>> {
    let c = find(&app, &id)?;
    let stage = c.stage(&body.stage).ok_or_else(|| not_found("stage"))?;
    let total = stage.hints.len();
    app.progress.lock().unwrap().update(&id, |p| {
        if p.stage_state(&body.stage) == StageState::Locked {
            return;
        }
        let sp = p.stages.entry(body.stage.clone()).or_default();
        sp.hints_revealed = (sp.hints_revealed + 1).min(total);
    });
    Ok(Json(detail(&app, c)))
}

async fn give_up(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
    Json(body): Json<StageBody>,
) -> ApiResult<Json<Value>> {
    let c = find(&app, &id)?;
    c.stage(&body.stage).ok_or_else(|| not_found("stage"))?;
    let state = app
        .progress
        .lock()
        .unwrap()
        .get(&id)
        .stage_state(&body.stage);
    if state != StageState::Active {
        return Err(conflict("that stage isn't the one in progress"));
    }
    app.finish_stage(c, &body.stage, StageState::Revealed);
    request_check(&app, &id);
    Ok(Json(detail(&app, c)))
}

async fn open_editor(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
) -> ApiResult<StatusCode> {
    find(&app, &id)?;
    let ws = app.workspace(&id);
    if !ws.exists() {
        return Err(conflict("start the challenge first"));
    }
    match std::process::Command::new("code").arg(&ws).spawn() {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(_) => Err(conflict(
            "The `code` command isn't on your PATH. In VS Code run \"Shell Command: Install 'code' command in PATH\", or open the folder yourself.",
        )),
    }
}

#[derive(Deserialize)]
struct HeartbeatBody {
    seconds: u64,
}

async fn heartbeat(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
    Json(body): Json<HeartbeatBody>,
) -> ApiResult<StatusCode> {
    find(&app, &id)?;
    let mut store = app.progress.lock().unwrap();
    if store.get(&id).started() {
        store.update(&id, |p| p.elapsed_seconds += body.seconds.min(60));
    }
    Ok(StatusCode::NO_CONTENT)
}

fn started_workspace(app: &App, id: &str) -> ApiResult<std::path::PathBuf> {
    find(app, id)?;
    let ws = app.workspace(id);
    if !ws.exists() {
        return Err(conflict("start the challenge first"));
    }
    Ok(ws)
}

async fn files(State(app): State<Shared>, AxPath(id): AxPath<String>) -> ApiResult<Json<Value>> {
    let ws = started_workspace(&app, &id)?;
    Ok(Json(json!({ "files": workspace::list_files(&ws) })))
}

#[derive(Deserialize)]
struct FileQuery {
    path: String,
}

async fn read_file(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
    Query(q): Query<FileQuery>,
) -> ApiResult<Json<Value>> {
    let ws = started_workspace(&app, &id)?;
    let path = workspace::safe_join(&ws, &q.path).map_err(|_| bad("invalid path"))?;
    let content = std::fs::read_to_string(&path).map_err(|_| not_found("file"))?;
    Ok(Json(json!({ "path": q.path, "content": content })))
}

#[derive(Deserialize)]
struct FileBody {
    content: String,
}

async fn write_file(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
    Query(q): Query<FileQuery>,
    Json(body): Json<FileBody>,
) -> ApiResult<StatusCode> {
    let ws = started_workspace(&app, &id)?;
    let path = workspace::safe_join(&ws, &q.path).map_err(|_| bad("invalid path"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(io_failure)?;
    }
    let unchanged = std::fs::read_to_string(&path).is_ok_and(|old| old == body.content);
    if !unchanged {
        std::fs::write(&path, body.content).map_err(io_failure)?;
        // The watcher will see this too; asking directly keeps it snappy and is harmless twice.
        request_check(&app, &id);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// A name the filesystem refuses (too long, say) is the caller's mistake, not ours.
fn io_failure(e: std::io::Error) -> ApiError {
    if e.kind() == std::io::ErrorKind::InvalidFilename {
        bad("invalid path")
    } else {
        e.into()
    }
}

/// Like `write_file`, but only for a file that doesn't exist yet: never overwrites.
async fn create_file(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
    Query(q): Query<FileQuery>,
    Json(body): Json<FileBody>,
) -> ApiResult<StatusCode> {
    let ws = started_workspace(&app, &id)?;
    let path = workspace::safe_join(&ws, &q.path).map_err(|_| bad("invalid path"))?;
    workspace::create_new_file(&ws, &path, &body.content).map_err(|e| match e {
        CreateError::Exists => conflict("file already exists"),
        CreateError::IsFolder => conflict("a folder already exists at that path"),
        CreateError::ParentIsFile => bad("part of the path is a file, not a folder"),
        CreateError::BadName => bad("invalid path"),
        CreateError::Io(e) => io_failure(e),
    })?;
    request_check(&app, &id);
    Ok(StatusCode::CREATED)
}

fn sse_json(name: &str, data: &impl serde::Serialize) -> SseEvent {
    SseEvent::default()
        .event(name)
        .data(serde_json::to_string(data).unwrap_or_else(|_| "{}".into()))
}

async fn events(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
) -> ApiResult<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>> {
    find(&app, &id)?;
    let hub = app.hub(&id);
    let mut rx = hub.tx.subscribe();
    let current = hub.last_check.lock().unwrap().clone();
    let stream = async_stream(move |tx| async move {
        if let Some(check) = current {
            let _ = tx.send(sse_json("check", &check)).await;
        }
        loop {
            let event = match rx.recv().await {
                Ok(e) => e,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => Event::Progress,
                Err(_) => break,
            };
            let sse = match event {
                Event::Check(c) => sse_json("check", &c),
                Event::Files(paths) => sse_json("files", &json!({ "paths": paths })),
                Event::Progress => sse_json("progress", &json!({})),
            };
            if tx.send(sse).await.is_err() {
                break;
            }
        }
    });
    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

/// Tiny helper: run a producer task and expose what it sends as an SSE stream.
fn async_stream<F, Fut>(producer: F) -> impl Stream<Item = Result<SseEvent, Infallible>>
where
    F: FnOnce(tokio::sync::mpsc::Sender<SseEvent>) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    use tokio_stream::StreamExt;
    let (tx, rx) = tokio::sync::mpsc::channel(32);
    tokio::spawn(producer(tx));
    tokio_stream::wrappers::ReceiverStream::new(rx).map(Ok)
}

async fn tutor_history(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
) -> ApiResult<Json<Value>> {
    find(&app, &id)?;
    let p = app.progress.lock().unwrap().get(&id);
    Ok(Json(json!({ "messages": p.tutor_messages })))
}

#[derive(Deserialize)]
struct TutorBody {
    message: String,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    attachment: Option<String>,
}

async fn tutor_ask(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
    Json(body): Json<TutorBody>,
) -> ApiResult<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>> {
    started_workspace(&app, &id)?;
    if !app.tutor.available {
        return Err(conflict(
            app.tutor
                .detail
                .clone()
                .unwrap_or_else(|| "The tutor isn't available.".into()),
        ));
    }
    if body.message.trim().is_empty() {
        return Err(bad("message is empty"));
    }
    let hub = app.hub(&id);
    if hub.tutor_busy.swap(true, Ordering::SeqCst) {
        return Err(conflict("The tutor is still answering your last message."));
    }
    let kind = match body.kind.as_deref() {
        Some("explain") => "explain",
        Some("review") => "review",
        _ => "chat",
    };
    let mut rx = tutor::ask(
        app.clone(),
        id.clone(),
        tutor::Request {
            message: body.message,
            kind: kind.to_string(),
            attachment: body.attachment,
        },
    );
    let stream = async_stream(move |tx| async move {
        while let Some(event) = rx.recv().await {
            let (sse, last) = match event {
                TutorEvent::Delta(text) => (sse_json("delta", &json!({ "text": text })), false),
                TutorEvent::Tool { name, detail } => (
                    sse_json("tool", &json!({ "name": name, "detail": detail })),
                    false,
                ),
                TutorEvent::Done(text) => (sse_json("done", &json!({ "text": text })), true),
                TutorEvent::Error(message) => {
                    (sse_json("error", &json!({ "message": message })), true)
                }
            };
            if tx.send(sse).await.is_err() || last {
                break;
            }
        }
    });
    Ok(Sse::new(stream))
}

async fn tutor_clear(
    State(app): State<Shared>,
    AxPath(id): AxPath<String>,
) -> ApiResult<StatusCode> {
    find(&app, &id)?;
    app.progress.lock().unwrap().update(&id, |p| {
        p.tutor_session = None;
        p.tutor_messages.clear();
    });
    Ok(StatusCode::NO_CONTENT)
}

async fn static_file(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    let (file, served) = match WebAssets::get(path) {
        Some(f) => (Some(f), path),
        None => (WebAssets::get("index.html"), "index.html"),
    };
    match file {
        Some(file) => {
            let mime = mime_guess::from_path(served).first_or_octet_stream();
            let cache = if served == "index.html" { "no-cache" } else { "public, max-age=31536000, immutable" };
            (
                [
                    (header::CONTENT_TYPE, mime.as_ref().to_string()),
                    (header::CACHE_CONTROL, cache.to_string()),
                ],
                file.data.into_owned(),
            )
                .into_response()
        }
        None => (
            StatusCode::NOT_FOUND,
            "The web UI hasn't been built. Run `npm install && npm run build` in web/, then rebuild.",
        )
            .into_response(),
    }
}
