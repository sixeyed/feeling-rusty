# Feeling Rusty?

> This repo is 100% Claude-generated.

A local practice app that takes you from Rust beginner to someone who can pick up a real issue on a real Rust project.

You run one command. A page opens with four panels: the **problem**, an **editor**, the **runner** showing live test results, and a **tutor** (Claude Code) that can read your code and explain what's going wrong. Each challenge is a real cargo project on your disk, so you can also work in your own editor with rust-analyzer; every save re-runs the checks.

A challenge is one core exercise plus three stretches, 30–50 minutes in all. Nine levels run from foundations to a maintainer track where you investigate and fix issues in realistic repositories. Each challenge has graded hints, a walkthrough once you're done, and a library of reading links for its topics.

## Status

Levels 1 and 2 are complete: 13 challenges covering every topic planned for them. Levels 3 to 9 have one challenge each so far and are greyed out until they're finished. Tested on macOS; Linux and Windows haven't been tried yet.

## Inspiration

- [Python Workout, 2nd ed.](https://www.manning.com/books/python-workout-second-edition) by Reuven M. Lerner (Manning): the shape of each challenge, an exercise followed by working it out, a solution, and exercises that go beyond it.
- [Rustlings](https://github.com/rust-lang/rustlings): short exercises that get you reading and fixing Rust. Rustlings is the quick drill; this is the longer workout. If you've finished Rustlings, you're ready for Level 2 or 3 here.

## Run it

You need [Rust](https://rustup.rs). For the tutor you also need [Claude Code](https://claude.com/claude-code), signed in; everything else works without it.

```
cargo install --git https://github.com/sixeyed/feeling-rusty feeling-rusty
rusty
```

That installs the `rusty` command, which starts the app on http://127.0.0.1:7878 and opens your browser. The challenges are built into the binary.

Your challenge workspaces live in `~/feeling-rusty/<challenge-id>/`. Progress is kept in your user data directory (on macOS, `~/Library/Application Support/feeling-rusty/`).

| Command | What it does |
|---|---|
| `rusty` | Start the app on http://127.0.0.1:7878 and open the browser |
| `rusty serve --port 9000 --no-open` | Same, with options |
| `rusty list` | List the challenges |
| `rusty verify` | Check every challenge (for authors) |

Options: `--home <dir>` moves the workspaces, `--data <dir>` moves progress and build caches, `--content <dir>` loads challenges from a folder instead of the built-in set, `--tutor-model <name>` picks the tutor's model (default `sonnet`), `--all-levels` opens levels whose content isn't finished yet. Each can also be set with an environment variable: `RUSTY_HOME`, `RUSTY_DATA`, `RUSTY_CONTENT`, `RUSTY_TUTOR_MODEL`, `RUSTY_ALL_LEVELS`, `RUSTY_HOST`.

The app only listens on this machine by default. To use it from another machine, run `rusty serve --host 0.0.0.0 --no-open` and browse to `http://<this-machine>:7878`. There is no login, and the app can edit files and run cargo, so only do this on a network you trust.

## How the tutor behaves

It coaches. It reads your files and the latest check results, explains errors in plain words, and gives the smallest hint that gets you moving. It won't paste the solution; if you want out, "Give up on this stage" reveals the walkthrough and unlocks the next stage. It has read-only access to the challenge folder and cannot run commands. It runs on your own Claude Code login, so its usage counts against your plan.

## Repository layout

| Path | What's there |
|---|---|
| `crates/feeling-rusty/` | The engine: a Rust binary (axum, tokio) that serves the UI, watches your files, runs cargo, and drives the tutor |
| `web/` | The UI (Svelte). `web/dist` is the built copy the binary embeds |
| `content/` | The challenges, one cargo project each, plus the level list and the topic plan with its reading links |
| `docs/design.md` | The design: goals and the decisions behind it |
| `docs/authoring.md` | How to write a challenge |
| `docs/api.md` | The engine's HTTP API |

## Working on it

```
cargo run -- --content content        # engine, reading challenges live from the repo
cd web && npm install && npm run dev  # UI with hot reload, proxying /api to the engine
cd web && npm run build               # refresh web/dist before building a release binary
cargo run -- --content content verify # check all challenges
```

## Licence

MIT. See [LICENSE](LICENSE).
