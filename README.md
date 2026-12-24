# Feeling Rusty?

> This repo is 100% Claude-generated.

A local practice app that takes you from Rust beginner to someone who can pick up a real issue on a real Rust project.

You run one command. A page opens with four panels: the **problem**, an **editor**, the **runner** showing live test results, and a **tutor** (Claude Code) that can read your code and explain what's going wrong. Each challenge is a real cargo project on your disk, so you can also work in your own editor with rust-analyzer; every save re-runs the checks.

A challenge is one core exercise plus three stretches, 30–50 minutes in all, or an hour in the maintainer track. Eleven levels run from foundations to a maintainer track where you investigate and fix issues in realistic repositories. Each challenge has graded hints, a walkthrough once you're done, and a library of reading links for its topics.

## Status

All eleven levels are complete: 80 challenges covering every topic planned for them. Developed on macOS. CI builds and tests everything on Linux, and the container image is Linux (amd64 and arm64). Windows hasn't been tried yet.

## Inspiration

- [Python Workout, 2nd ed.](https://www.manning.com/books/python-workout-second-edition) by Reuven M. Lerner (Manning): the shape of each challenge, an exercise followed by working it out, a solution, and exercises that go beyond it.
- [Rustlings](https://github.com/rust-lang/rustlings): short exercises that get you reading and fixing Rust. Rustlings is the quick drill; this is the longer workout. If you've finished Rustlings, you're ready for Level 2 or 3 here.

## Run it

You need [Rust](https://rustup.rs) 1.100 or newer (`rustup update` if you installed it a while ago). For the tutor you also need [Claude Code](https://claude.com/claude-code), signed in; everything else works without it. Three Level 11 challenges (Issue #131, PR #152 and Issue #180) need [git](https://git-scm.com), 2.39 or later, because their workspaces come with the project's history. [cargo-deny](https://embarkstudios.github.io/cargo-deny/) is optional: without it, the capstone's `deny` check is skipped and the page shows the command that installs it.

```
cargo install --locked --git https://github.com/sixeyed/feeling-rusty feeling-rusty
rusty
```

That installs the `rusty` command, which starts the app on http://127.0.0.1:7878 and opens your browser. The challenges are built into the binary.

### Or run it in a container

No Rust install needed; the image has the toolchain, clippy, rustfmt and Claude Code in it, for amd64 and arm64. It also carries a pinned nightly with Miri, which some Level 10 stages run, cargo-deny for the Level 11 capstone, and git with a fallback identity ("Rusty learner"), so you can commit in a workspace before you set your own `user.name` and `user.email`:

```
docker run -d -p 7878:7878 -v feeling-rusty:/data -e RUSTY_ALLOWED_HOSTS=localhost ghcr.io/sixeyed/feeling-rusty:0.1
```

Then browse to http://localhost:7878. `RUSTY_ALLOWED_HOSTS=localhost` makes the app answer only to the loopback names (`localhost`, `127.0.0.1`, `[::1]` and any name ending in `.localhost`, on any port), which stops a web page reaching it through DNS tricks. To browse from another machine, add the name or address you use for this one, e.g. `-e RUSTY_ALLOWED_HOSTS=localhost,my-laptop.lan` or `-e RUSTY_ALLOWED_HOSTS=localhost,192.168.1.10`. Your workspaces and progress are kept in the `feeling-rusty` volume, and you edit in the page's own editor. Its **New file** button creates files too, such as a new test file or a crate in a new folder.

The image already holds the crates the challenges use, in the home of the user it runs as (uid 10001), so nothing large is downloaded. But the first time you check a challenge that uses crates, cargo still asks crates.io which versions exist, so that first check needs the network. To run a container with no network, start it with `-e CARGO_NET_OFFLINE=true`, and cargo works out versions from the crates in the image. That has two limits:

- You can't add a crate the challenges don't use.
- A workspace built by an earlier image may have a `Cargo.lock` that pins versions the new image doesn't hold. The check then stops with an error such as "failed to download `log v0.4.20`" and "attempting to make an HTTP request, but --offline was specified". Delete that challenge's `Cargo.lock`, in `/data/workspaces/<challenge-id>/` in the volume, or use **Reset challenge**.

For the tutor, the container needs a Claude Code token. Run `claude setup-token` on a machine where you're signed in, put the token in the `CLAUDE_CODE_OAUTH_TOKEN` environment variable, and pass it through:

```
docker run -d -p 7878:7878 -v feeling-rusty:/data -e RUSTY_ALLOWED_HOSTS=localhost -e CLAUDE_CODE_OAUTH_TOKEN ghcr.io/sixeyed/feeling-rusty:0.1
```

`0.1` always points at the newest 0.1.x release, so you pick up fixes without changing the command. Each release also gets its own version tag (`X.Y.Z`) if you want to pin one, and `latest`; `edge` is the newest build of `main`, and every build also gets a `sha-<commit>` tag. The Helm chart uses the release that matches its own version.

### Or on Kubernetes

The Helm chart runs the same image with a volume for workspaces and progress. Each release publishes it to ghcr.io next to the image:

```
kubectl create namespace feeling-rusty
kubectl -n feeling-rusty create secret generic claude-token \
  --from-literal=CLAUDE_CODE_OAUTH_TOKEN="$CLAUDE_CODE_OAUTH_TOKEN"
helm install rusty oci://ghcr.io/sixeyed/charts/feeling-rusty \
  -n feeling-rusty --set tutor.existingSecret=claude-token
```

That installs the newest release; add `--version X.Y.Z` to pin one. Installing from an OCI registry needs Helm 3.8 or later. `helm show values oci://ghcr.io/sixeyed/charts/feeling-rusty` lists the options: ingress, storage, resources, the tutor's model.

From a clone of this repo you can install the chart in `chart/` instead, which runs the image version in its `appVersion`:

```
helm install rusty ./chart -n feeling-rusty --set tutor.existingSecret=claude-token
```

The app has no login of its own and runs learners' code through cargo, so put authentication in front of any ingress that others can reach. With the ingress enabled, the chart tells the app to answer only to `ingress.host` (and `localhost`, for `kubectl port-forward`); set `allowedHosts` to name others.

The chart has no setting for running cargo offline, so the pod needs to reach crates.io for the first check of a challenge that uses crates.

### Commands and options

Your challenge workspaces live in `~/feeling-rusty/<challenge-id>/`. Progress (`progress.json`) and the build cache (`target/`) are kept in your user data directory: `~/Library/Application Support/feeling-rusty/` on macOS, `~/.local/share/feeling-rusty/` on Linux, `%APPDATA%\feeling-rusty\` on Windows. In the container everything is under `/data`: workspaces in `/data/workspaces`, progress and the build cache in `/data/app`.

| Command | What it does |
|---|---|
| `rusty` | Start the app on http://127.0.0.1:7878 and open the browser |
| `rusty serve --port 9000 --no-open` | Same, with options |
| `rusty list` | List the challenges |
| `rusty verify` | Check every challenge (for authors) |

Options for every command: `--home <dir>` moves the workspaces, `--data <dir>` moves progress and build caches, `--content <dir>` loads challenges from a folder instead of the built-in set.

Options for `rusty serve`: `--port` (default 7878), `--host` (default 127.0.0.1), `--no-open` leaves the browser alone, `--tutor-model <name>` picks the tutor's model (default `sonnet`), `--all-levels` opens any level that isn't marked ready in `content/levels.toml`, for authoring, `--allowed-host <name>` (repeatable) adds a host name the app answers to besides `localhost` and the address it listens on.

Environment variables: `RUSTY_HOME`, `RUSTY_DATA`, `RUSTY_CONTENT`, `RUSTY_HOST`, `RUSTY_ALLOWED_HOSTS` (comma-separated), `RUSTY_TUTOR_MODEL` and `RUSTY_ALL_LEVELS`. All of them also apply to plain `rusty`, which runs `rusty serve` with its defaults.

The app only listens on this machine by default. To use it from another machine, run `rusty serve --host 0.0.0.0 --no-open` and browse to `http://<this-machine>:7878`. There is no login, and the app can edit files and run cargo, so only do this on a network you trust. Add `--allowed-host <this-machine>` with the name you browse to. The app then refuses requests that name any other host, and requests from pages on any other host, which stops a web page reaching it through DNS tricks. Without `--allowed-host`, on `0.0.0.0` the app answers to any host name, and it only refuses a page whose own address differs from the one in the request; a page that uses DNS rebinding to give its own name to your machine's address gets through.

### Upgrading

Your workspaces and progress are kept across upgrades.

```
cargo install --locked --force --git https://github.com/sixeyed/feeling-rusty feeling-rusty
docker pull ghcr.io/sixeyed/feeling-rusty:0.1    # then remove and re-run the container; the volume stays
helm upgrade rusty oci://ghcr.io/sixeyed/charts/feeling-rusty -n feeling-rusty --reuse-values
```

### Starting over

**Reset challenge** on a challenge's page deletes its workspace and your progress on it. To start everything again, stop the app and delete `progress.json` from the data directory and the challenge folders in your workspaces directory.

### Troubleshooting

- **A check fails with "failed to download" and "--offline was specified"** (in a container started with `CARGO_NET_OFFLINE=true`): the challenge's `Cargo.lock` pins a version the image doesn't hold. Delete `Cargo.lock` from the challenge's folder in `/data/workspaces/`, or reset the challenge. Without that variable and with no network, a first check stops with "failed to get `chrono` as a dependency" and "Could not resolve host: index.crates.io": give the container the network, or start it with `-e CARGO_NET_OFFLINE=true`.
- **The port is in use:** run `rusty serve --port 9000`, or map another port with `docker run -p 9000:7878 ...`.
- **"Cargo wasn't found":** install Rust from [rustup.rs](https://rustup.rs), then restart `rusty`.
- **The tutor is off:** the page says why. Run `claude` once and sign in, or set `CLAUDE_CODE_OAUTH_TOKEN` to a token from `claude setup-token` (`ANTHROPIC_API_KEY` works too), then restart `rusty`.

## How the tutor behaves

It coaches. It reads your files and the latest check results, explains errors in plain words, and gives the smallest hint that gets you moving. It won't paste the solution; if you want out, "Give up on this stage" reveals the walkthrough and unlocks the next stage. It has read-only access to the challenge folder and cannot run commands. It runs on your own Claude Code login, so its usage counts against your plan.

## Repository layout

| Path | What's there |
|---|---|
| `crates/feeling-rusty/` | The engine: a Rust binary (axum, tokio) that serves the UI, watches your files, runs cargo, and drives the tutor |
| `web/` | The UI (Svelte). `web/dist` is the built copy the binary embeds |
| `Dockerfile`, `chart/` | The container image and a Helm chart for it; `.github/workflows/image.yml` builds and publishes both |
| `.github/workflows/ci.yml`, `codeql.yml` | CI for pushes to main, pull requests and a weekly run (format, lints, tests, challenges, dependencies, web build, chart), and CodeQL scanning |
| `scripts/` | `check.sh` runs what CI runs; `check-versions.sh` checks the crate and chart versions agree; `verify-challenge.sh` is a quick shell check of one challenge |
| `rust-toolchain.toml` | The Rust version and components the repo is built and tested with |
| `deny.toml` | The dependency policy `cargo deny check` enforces: advisories, licences, bans and sources |
| `content/` | The challenges, one cargo project each, plus the level list and the topic plan with its reading links |
| `docs/design.md` | The design: goals and the decisions behind it |
| `docs/authoring.md` | How to write a challenge |
| `docs/api.md` | The engine's HTTP API |
| `docs/plans/` | The design record for each level's content, kept as history rather than maintained as docs |

## Working on it

```
cargo run -- --content content        # engine, reading challenges live from the repo
cd web && npm install && npm run dev  # UI with hot reload, proxying /api to the engine
cd web && npm run build               # refresh web/dist before building a release binary
cargo run -- --content content verify # check all challenges
scripts/check.sh                      # run what CI runs: fmt, clippy, tests, challenges, cargo-deny, web build
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for what the checks are for and the lint policy, and [SECURITY.md](SECURITY.md) for how to report a vulnerability.

## Licence

MIT. See [LICENSE](LICENSE). The logo is drawn from [Victor Mono](https://rubjo.github.io/victor-mono/) Italic, which is under the SIL Open Font License.
