# Engine HTTP API

The `rusty` binary serves the web UI and this JSON API on `http://127.0.0.1:7878`. All paths below are under `/api`. Errors are `{ "error": "message" }` with a 4xx/5xx status.

## Types

```ts
type Status = "new" | "started" | "passed" | "mastered";
type Kind = "write" | "fix-compile" | "fix-bug" | "refactor" | "extend" | "issue" | "capstone";

interface ChallengeSummary {
  id: string;               // e.g. "l1-parking-meter"
  title: string;
  level: number;            // 1..10
  kind: Kind;
  summary: string;          // one line
  estimate_minutes: number;
  topics: string[];
  status: Status;           // passed = core done; mastered = every stage done
  stages_total: number;
  stages_done: number;      // passed or revealed
}

interface Level { level: number; title: string; description: string; available: boolean; challenges: ChallengeSummary[]; }

interface AppState {
  levels: Level[];
  suggested: string | null;                        // challenge id to do next
  tutor: { available: boolean; reason: string | null };  // reason set when unavailable
  cargo: { available: boolean; version: string | null };
  workspace_root: string;                          // e.g. /Users/x/feeling-rusty
  version: string;                                 // the app's version, e.g. 0.1.4
}

type StageState = "locked" | "active" | "passed" | "revealed";   // revealed = learner gave up on it

interface Stage {
  id: string;               // "core", "stretch1", "stretch2", "stretch3"
  title: string;
  state: StageState;
  brief: string | null;     // markdown; null while locked
  hints_total: number;
  hints: string[];          // markdown, only the ones revealed so far, in order
  walkthrough: string | null; // markdown; set once passed or revealed
}

interface ChallengeDetail extends ChallengeSummary {
  prerequisites: string[];  // challenge ids, advisory only
  can_open_editor: boolean;  // the server has VS Code's `code` command on its PATH
  library: { id: string; title: string; links: { title: string; url: string }[] }[];  // further reading per topic; topics without links are left out
  intro: string;            // markdown shown above the stages
  started: boolean;
  workspace: string | null; // absolute path once started
  stages: Stage[];
  solution: { path: string; content: string }[] | null; // set when every stage is passed or revealed
  check: CheckResult | null;  // latest check
  elapsed_seconds: number;    // time with the challenge page open, informational
}

type CheckStatus = "running" | "passed" | "failed" | "build-error";

// "not-run": the build failed, the tests were stopped for taking too long before this one finished, the test binary
// aborted or crashed before it finished (the item's output then starts by saying so and naming these tests, followed by
// the panic message libtest had captured, then cargo's stderr), or Miri stopped the test binary at undefined behaviour
// in an earlier test (that test is "failed", with Miri's report as its output).
interface TestResult { name: string; status: "passed" | "failed" | "ignored" | "not-run"; output: string | null; }

interface CheckItem {
  kind: "test" | "clippy" | "fmt" | "doctest" | "unit" | "regression" | "answer" | "source" | "miri" | "deny";
  title: string;            // human label, e.g. "Tests", "Tests with the serde feature", "Clippy is clean", "tests/regression.rs fails on the original code", "Tests under Miri", "Tests with no default features", "cargo deny check licenses bans sources"
  status: "passed" | "failed" | "build-error" | "skipped"; // skipped: a miri check where the pinned nightly or its Miri isn't installed, or Miri couldn't build its standard library, or a deny check where cargo-deny isn't installed; output says what to run
  tests: TestResult[];      // empty for non-test checks
  output: string;           // raw compiler / tool output, plain text, may be long; past 8 MB a stream keeps its first and last 4 MB, with a line saying how much was cut
}

interface CheckResult {
  seq: number;              // increases with every run
  status: CheckStatus;      // overall, for the unlocked stages
  started_at: string;       // RFC 3339
  duration_ms: number | null; // null while running
  stages: { stage: string; status: "passed" | "failed" | "build-error"; items: CheckItem[] }[]; // unlocked stages only
}

interface TutorMessage { role: "user" | "assistant"; kind: "chat" | "explain" | "review"; text: string; }
```

## Endpoints

| Method | Path | Body | Returns | Notes |
|---|---|---|---|---|
| GET | `/healthz` | | `ok` | For container probes. The only endpoint without the Host and Origin check below. |
| GET | `/state` | | `AppState` | |
| GET | `/challenges/{id}` | | `ChallengeDetail` | |
| POST | `/challenges/{id}/start` | | `ChallengeDetail` | Creates the workspace from the starter. Idempotent. Kicks off a first check. For a challenge with a history the workspace is a git repository replayed from the challenge's patches; where git isn't installed this returns 500 with an `error` that says so, and makes no workspace. |
| POST | `/challenges/{id}/reset` | | `ChallengeDetail` | Deletes workspace and progress for this challenge, then starts it again, replaying a history from the start. |
| POST | `/challenges/{id}/check` | | `202` | Run checks now. Results arrive on the event stream. Every check, this one or one the file watcher starts, first puts back any test file of an unlocked stage that's missing from the workspace (never overwriting one that's there). |
| POST | `/challenges/{id}/hint` | `{ "stage": "core" }` | `ChallengeDetail` | Reveals that stage's next hint. |
| POST | `/challenges/{id}/give-up` | `{ "stage": "core" }` | `ChallengeDetail` | Marks stage revealed, unlocks the next. |
| POST | `/challenges/{id}/open` | | `204` | Opens the workspace in VS Code (`code <path>`). 409 if `code` isn't on the PATH. |
| POST | `/challenges/{id}/heartbeat` | `{ "seconds": 15 }` | `204` | UI sends this while the challenge page is visible; adds to `elapsed_seconds`. |
| GET | `/challenges/{id}/files` | | `{ "files": string[] }` | Relative paths in the workspace, sorted. Excludes `target/`, `.git/`, `Cargo.lock` and `.DS_Store`, in any letter case, and any path `file` would refuse to open. |
| GET | `/challenges/{id}/file?path=src/lib.rs` | | `{ "path": string, "content": string }` | |
| PUT | `/challenges/{id}/file?path=src/lib.rs` | `{ "content": string }` | `204` | Saving triggers a check, same as an external edit. |
| POST | `/challenges/{id}/file?path=tests/stamps.rs` | `{ "content": string }` | `201` | Creates a new file, and any missing folders. Never overwrites: 409 if a file or folder is already at the path, 400 if part of the path is a file. Triggers a check. |
| GET | `/challenges/{id}/events` | | SSE | See below. |
| GET | `/challenges/{id}/tutor` | | `{ "messages": TutorMessage[] }` | Conversation so far. |
| POST | `/challenges/{id}/tutor` | `{ "message": string, "kind": "chat" \| "explain" \| "review", "attachment": string \| null }` | SSE | See below. `attachment` is e.g. the failing test's output for `explain`. |
| DELETE | `/challenges/{id}/tutor` | | `204` | Forget the conversation. |

Every endpoint except `healthz` checks where the request comes from, before anything else, and refuses it with `403` and a plain-text reason naming the header:

- `Host` must be present and well formed, and be an allowed host: `localhost`, `127.0.0.1`, `[::1]`, any name ending in `.localhost`, the address `--host` binds to (unless it's a wildcard), and the names given with `--allowed-host` / `RUSTY_ALLOWED_HOSTS`. The port isn't compared. There must be only one, and an absolute-form request line must name the same host and port. Bound to `0.0.0.0` or `::` with no allowed hosts given, any well-formed `Host` is accepted, which leaves the API open to DNS rebinding: give the names you browse to.
- `Origin`, when sent, must be `http` or `https` on an allowed host (any port, so the Vite dev server works), or, when any `Host` is accepted, the same host and port as `Host` (a missing port counts as the scheme's default). There must be only one. `Origin: null` is refused. Requests without `Origin` are fine.

The API sends no CORS headers: it is same-origin only.

Every `/challenges/{id}` endpoint returns 404 for a challenge in a level that isn't open yet, unless the server runs with `--all-levels`. `files`, `file`, `open` and `POST tutor` return 409 until the challenge is started. `give-up` returns 409 unless the stage is the active one. `file` returns 400 for a path outside the workspace, one with a control character in it, or one under `target/` or `.git/` or named `Cargo.lock` or `.DS_Store` in any spelling a filesystem might treat as the same (any letter case, a trailing dot or space, a `:` stream, an NTFS short name, characters HFS+ ignores). So no name may contain `:` or end in a dot or a space, and none may be a Windows short name of those four (`GIT~1`, `TARGET~1`, `CARGO~1.LOC`, `DS_STO~1`, or the hashed form such as `GI7EBA~1` or `GI7EB~12`); a `~` and digits in other names, like `notes~1.md`, is fine. It also returns 400 for a path that goes through a link, or into the workspace's `.git` or `target` folder by a spelling those rules don't know. `POST tutor` returns 400 for an empty message; `kind` defaults to `chat`, and `attachment` may be left out. `heartbeat` counts at most 60 seconds per call. A `regression` check produces two `CheckItem`s: one for the test failing on the original code, one for it passing on the learner's. A `miri` check runs the stage's tests under Miri with the nightly pinned in the repo's `miri-toolchain` file; where that toolchain, its `miri` component or its `rust-src` isn't installed (`rust-src` isn't needed when `MIRI_SYSROOT` names a prebuilt one, as in the image), or Miri couldn't build its own standard library, its item is `skipped`, which counts neither for nor against the stage (a stage is never all `miri` checks), and a stage's status is never `skipped`. When Miri finds undefined behaviour the item is `failed` and `output` is Miri's report. A `deny` check runs `cargo deny --offline --config deny.toml check` with the checks it names in the workspace; where cargo-deny isn't installed its item is `skipped` in the same way, with the install command in `output`. Otherwise it's `passed` or `failed` with cargo-deny's report as `output`, and `failed` with a message saying so when the workspace has no `deny.toml`. It has no `tests`.

### Event stream: `GET /challenges/{id}/events`

Server-sent events, kept open while the challenge page is open.

| event | data | meaning |
|---|---|---|
| `check` | `CheckResult` | Sent when a check starts (`status: "running"`, stages empty) and when it finishes. |
| `files` | `{ "paths": string[] }` | Files changed on disk (by any editor, including the in-app one). The UI should reload open, non-dirty buffers and refresh the file list. |
| `progress` | `{}` | A stage changed state (passed, unlocked, revealed). Re-fetch `ChallengeDetail`. |

### Tutor stream: `POST /challenges/{id}/tutor`

The response body is an SSE stream for this one reply (read it with `fetch` and a stream reader; `EventSource` can't POST).

| event | data | meaning |
|---|---|---|
| `delta` | `{ "text": string }` | Next chunk of the reply (markdown). |
| `tool` | `{ "name": string, "detail": string }` | The tutor is reading a file, e.g. `Read` / `src/lib.rs`. Show as a small status line. |
| `done` | `{ "text": string }` | Full reply. Stream ends. |
| `error` | `{ "message": string }` | Something failed. Stream ends. |

Returns 409 `{ "error": ... }` if the tutor is unavailable or a reply is already in flight for this challenge.
