//! The HTTP API (see docs/api.md) and static file serving for the web UI.

use crate::access::{self, Refusal};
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
        // Every route above is checked; health is added after, so a Kubernetes
        // probe (which names the pod's IP) gets through. It reveals nothing.
        .route_layer(axum::middleware::from_fn_with_state(
            app.clone(),
            check_host_and_origin,
        ))
        .route("/healthz", get(|| async { "ok" }))
        .fallback(|| async { not_found("endpoint") });
    Router::new()
        .nest("/api", api)
        .fallback(static_file)
        .with_state(app)
}

/// Refuse a request whose `Host` or `Origin` isn't allowed (see access.rs), before
/// any handler runs. No CORS headers are ever added: the API is same-origin only.
async fn check_host_and_origin(
    State(app): State<Shared>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let headers = req.headers();
    // One of each at most; HTTP/2 sends `:authority`, which lands in the URI.
    let single = |name: header::HeaderName| -> Result<Option<&str>, ()> {
        let mut values = headers.get_all(&name).iter();
        match (values.next(), values.next()) {
            (None, _) => Ok(None),
            (Some(v), None) => v.to_str().map(Some).map_err(|_| ()),
            _ => Err(()),
        }
    };
    let uri_authority = req
        .uri()
        .authority()
        .map(axum::http::uri::Authority::as_str);
    let scheme = req.uri().scheme_str().unwrap_or("http");
    let host = match (single(header::HOST), uri_authority) {
        // An absolute-form request line naming somewhere else.
        (Ok(Some(h)), Some(u)) if !access::same_authority(h, u, scheme) => Err(Refusal::Authority),
        (Ok(Some(h)), _) => Ok(Some(h)),
        (Ok(None), u) => Ok(u),
        (Err(()), _) => Err(Refusal::Host),
    };
    let origin = single(header::ORIGIN).map_err(|()| Refusal::Origin);
    let verdict = match (host, origin) {
        (Err(r), _) | (_, Err(r)) => Err(r),
        (Ok(host), Ok(origin)) => app.cfg.hosts.check(host, origin),
    };
    let Err(refusal) = verdict else {
        return next.run(req).await;
    };
    let shown = |name: header::HeaderName| -> String {
        let value: Vec<_> = headers.get_all(&name).iter().collect();
        match value.as_slice() {
            [v] => match v.to_str() {
                Ok(v) if v.len() <= 200 && v.bytes().all(|b| (0x20..0x7f).contains(&b)) => {
                    format!(" {v:?}")
                }
                _ => String::new(),
            },
            _ => String::new(),
        }
    };
    let reason = match refusal {
        Refusal::NoHost => "Refused: the request has no Host header.".to_string(),
        Refusal::Authority => {
            "Refused: the request line names a different host from the Host header.".to_string()
        }
        Refusal::Host => format!(
            "Refused: the Host header{} isn't a name this app answers to. Start it with --allowed-host or RUSTY_ALLOWED_HOSTS to add one.",
            shown(header::HOST)
        ),
        Refusal::Origin => format!(
            "Refused: the Origin header{} isn't allowed to use this app's API.",
            shown(header::ORIGIN)
        ),
    };
    (
        StatusCode::FORBIDDEN,
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        reason,
    )
        .into_response()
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
    let path = workspace::resolve(&ws, &q.path).map_err(|_| bad("invalid path"))?;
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
    let path = workspace::resolve(&ws, &q.path).map_err(|_| bad("invalid path"))?;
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
    let path = workspace::resolve(&ws, &q.path).map_err(|_| bad("invalid path"))?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::HostPolicy;
    use crate::app::{Config, ToolInfo};
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    const ID: &str = "l8-x";

    /// A real router over a one-challenge content set, with the challenge started.
    fn started(bind: &str, allowed: &[&str]) -> (tempfile::TempDir, Router, Shared) {
        let dir = tempfile::tempdir().unwrap();
        let content_dir = dir.path().join("content/l8-x");
        std::fs::create_dir_all(content_dir.join("starter/src")).unwrap();
        std::fs::write(
            content_dir.join("challenge.toml"),
            "id = \"l8-x\"\ntitle = \"X\"\nlevel = 8\nkind = \"write\"\nsummary = \"s\"\nestimate_minutes = 5\n\n[[stage]]\nid = \"core\"\ntitle = \"Core\"\n",
        )
        .unwrap();
        std::fs::write(content_dir.join("starter/Cargo.toml"), "").unwrap();
        std::fs::write(content_dir.join("starter/src/lib.rs"), "// starter\n").unwrap();
        let content = crate::content::Content::load(&dir.path().join("content")).unwrap();
        let allowed: Vec<String> = allowed.iter().map(ToString::to_string).collect();
        let cfg = Config {
            workspace_root: dir.path().join("ws"),
            data_dir: dir.path().join("data"),
            tutor_model: "sonnet".into(),
            all_levels: true,
            hosts: HostPolicy::new(bind.parse().unwrap(), &allowed).unwrap(),
        };
        let off = || ToolInfo {
            available: false,
            detail: None,
        };
        let app: Shared = Arc::new(App::new(content, cfg, off(), off()).unwrap());
        let c = app.content.get(ID).unwrap();
        app.start(c).unwrap();
        (dir, router(app.clone()), app)
    }

    async fn send(router: &Router, req: Request<Body>) -> (StatusCode, String) {
        let res = router.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let body = axum::body::to_bytes(res.into_body(), 1 << 20)
            .await
            .unwrap();
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    fn get(uri: &str, host: &str) -> Request<Body> {
        Request::get(uri)
            .header("host", host)
            .body(Body::empty())
            .unwrap()
    }

    fn put(uri: &str, host: &str, origin: Option<&str>, content: &str) -> Request<Body> {
        let mut b = Request::put(uri)
            .header("host", host)
            .header("content-type", "application/json");
        if let Some(o) = origin {
            b = b.header("origin", o);
        }
        b.body(Body::from(json!({ "content": content }).to_string()))
            .unwrap()
    }

    const FILES: &str = "/api/challenges/l8-x/files";
    const LIB: &str = "/api/challenges/l8-x/file?path=src%2Flib.rs";

    fn lib(app: &Shared) -> String {
        std::fs::read_to_string(app.workspace(ID).join("src/lib.rs")).unwrap()
    }

    #[tokio::test]
    async fn a_read_needs_an_allowed_host() {
        let (_dir, router, _app) = started("127.0.0.1", &[]);
        let (status, body) = send(&router, get(FILES, "127.0.0.1:7878")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(body.contains("src/lib.rs"));
        let (status, body) = send(&router, get(FILES, "evil.example:7878")).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(body.contains("Host"), "{body}");
        assert!(!body.contains("src/lib.rs"));
        let no_host = Request::get(FILES).body(Body::empty()).unwrap();
        assert_eq!(send(&router, no_host).await.0, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn a_write_needs_an_allowed_host_and_origin() {
        let (_dir, router, app) = started("127.0.0.1", &[]);
        let (status, _) = send(&router, put(LIB, "evil.example", None, "// evil\n")).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(lib(&app), "// starter\n");
        let bad_origin = put(
            LIB,
            "localhost:7878",
            Some("http://evil.example"),
            "// evil\n",
        );
        let (status, body) = send(&router, bad_origin).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(body.contains("Origin"), "{body}");
        assert_eq!(lib(&app), "// starter\n");
        let null_origin = put(LIB, "localhost:7878", Some("null"), "// evil\n");
        assert_eq!(send(&router, null_origin).await.0, StatusCode::FORBIDDEN);
        let good = put(
            LIB,
            "localhost:7878",
            Some("http://localhost:7878"),
            "// mine\n",
        );
        assert_eq!(send(&router, good).await.0, StatusCode::NO_CONTENT);
        assert_eq!(lib(&app), "// mine\n");
    }

    #[tokio::test]
    async fn a_wildcard_bind_answers_any_host_but_not_a_foreign_origin() {
        let (_dir, router, app) = started("0.0.0.0", &[]);
        assert_eq!(
            send(&router, get(FILES, "my-laptop.lan:7878")).await.0,
            StatusCode::OK
        );
        let foreign = put(
            LIB,
            "my-laptop.lan:7878",
            Some("http://evil.example"),
            "// evil\n",
        );
        assert_eq!(send(&router, foreign).await.0, StatusCode::FORBIDDEN);
        assert_eq!(lib(&app), "// starter\n");
        let same = put(
            LIB,
            "my-laptop.lan:7878",
            Some("http://my-laptop.lan:7878"),
            "// mine\n",
        );
        assert_eq!(send(&router, same).await.0, StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn two_hosts_two_origins_or_a_foreign_absolute_uri_are_refused() {
        let (_dir, router, _app) = started("127.0.0.1", &[]);
        let two_hosts = Request::get(FILES)
            .header("host", "localhost:7878")
            .header("host", "evil.example")
            .body(Body::empty())
            .unwrap();
        assert_eq!(send(&router, two_hosts).await.0, StatusCode::FORBIDDEN);
        let two_origins = Request::get(FILES)
            .header("host", "localhost:7878")
            .header("origin", "http://localhost:7878")
            .header("origin", "http://evil.example")
            .body(Body::empty())
            .unwrap();
        assert_eq!(send(&router, two_origins).await.0, StatusCode::FORBIDDEN);
        let absolute = get(&format!("http://evil.example{FILES}"), "localhost:7878");
        assert_eq!(send(&router, absolute).await.0, StatusCode::FORBIDDEN);
        let same = get(&format!("http://localhost:7878{FILES}"), "localhost:7878");
        assert_eq!(send(&router, same).await.0, StatusCode::OK);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn no_file_route_follows_a_link_into_git() {
        let (_dir, router, app) = started("127.0.0.1", &[]);
        let ws = app.workspace(ID);
        std::fs::create_dir_all(ws.join(".git/hooks")).unwrap();
        std::fs::write(ws.join(".git/hooks/keep"), "kept\n").unwrap();
        std::os::unix::fs::symlink(ws.join(".git"), ws.join("link")).unwrap();
        let uri = "/api/challenges/l8-x/file?path=link%2Fhooks%2Fpre-commit";
        let host = "localhost:7878";
        let (status, _) = send(&router, put(uri, host, None, "#!/bin/sh\n")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let create = Request::post(uri)
            .header("host", host)
            .header("content-type", "application/json")
            .body(Body::from(json!({ "content": "#!/bin/sh\n" }).to_string()))
            .unwrap();
        assert_eq!(send(&router, create).await.0, StatusCode::BAD_REQUEST);
        assert!(!ws.join(".git/hooks/pre-commit").exists());
        let read = get("/api/challenges/l8-x/file?path=link%2Fhooks%2Fkeep", host);
        assert_eq!(send(&router, read).await.0, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn health_and_the_page_itself_need_no_allowed_host() {
        // Kubernetes probes the pod by its IP, whatever hosts are allowed.
        let (_dir, router, _app) = started("0.0.0.0", &["rusty.example.com"]);
        let (status, body) = send(&router, get("/api/healthz", "10.1.2.3:7878")).await;
        assert_eq!((status, body.as_str()), (StatusCode::OK, "ok"));
        let (status, body) = send(&router, get("/", "evil.example")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("<html"), "{body}");
        assert_eq!(
            send(&router, get(FILES, "10.1.2.3:7878")).await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            send(&router, get(FILES, "rusty.example.com")).await.0,
            StatusCode::OK
        );
    }
}
