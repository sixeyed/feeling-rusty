# Contributing

Thanks for helping. This repo is also an example of how a Rust project can keep itself honest, so the checks below are part of what it teaches.

## Before you push

Run:

```
scripts/check.sh
```

It runs the same commands as CI (`.github/workflows/ci.yml`), one job after another, and stops at the first failure. You need rustup, git, Node with npm, Helm, and cargo-deny (`cargo install --locked cargo-deny@0.22.3`, the version in `cargo-deny-release`). The engine's tests and `verify` run git, to build the challenges' workspaces and replay their histories. The script also installs the nightly named in `miri-toolchain`, with Miri (about 600 MB): some of the engine's tests run Miri and fail without it, and `verify` uses it for the challenges' `miri` checks (without it they're skipped, and verify says how many).

What each check is for:

- `cargo fmt --check`: the code is formatted the standard way, so diffs only show real changes.
- `cargo clippy --all-targets --locked -- -D warnings`: the engine meets the lint policy below; any warning fails.
- `cargo test --locked`: the engine's unit tests pass, with the versions in `Cargo.lock`; the `miri` check's tests need the pinned nightly.
- `cargo run --locked -- --content content verify`: every challenge's starter fails, its solution passes every stage, and the solution is clean under clippy and rustfmt.
- `cargo deny --all-features check`: dependencies meet the policy in `deny.toml`.
- `helm lint --strict` and `helm template` on `chart/`, and `scripts/check-versions.sh`: the chart is valid and carries the same version as the crate.
- `npm ci`, `npm run check` and `npm run build` in `web/`: the UI installs from its lockfile, type-checks and builds.
- `test -z "$(git status --porcelain -- web/dist)"`: the committed `web/dist`, which the binary embeds, matches a fresh build, with no changed or new files. If it fails, commit the rebuilt `web/dist`.

CI builds the web UI with the Node version in `web/.nvmrc`; use the same major locally if you can.

CodeQL also scans the engine, the UI and the workflows on GitHub (`.github/workflows/codeql.yml`); it leaves the challenges under `content/` out, and there's no local equivalent in the script.

## Lint policy

The lints live in the root `Cargo.toml`, under `[workspace.lints]`: unsafe code is forbidden, and clippy's `pedantic` group is on, with a few single lints. The rustfmt and clippy settings are the defaults, so there is no `rustfmt.toml` or `clippy.toml`.

The policy covers the engine only. The challenges under `content/` are separate cargo projects that keep the default lints, because that's what learners' code is checked with.

## Adding a lint exception

Fix the code if you can. If a lint is wrong for one item, put an `expect` on that item with the reason:

```rust
#[expect(
    clippy::too_many_lines,
    reason = "one arm per subcommand; splitting main would only spread the startup sequence out"
)]
```

`expect` works like `allow`, but warns if the lint stops firing, so stale exceptions don't pile up. Clippy's `allow_attributes_without_reason` lint fails the build if the reason is missing.

If a lint is noise for the whole codebase, allow it in the `[workspace.lints.clippy]` table with a one-line comment giving the reason. An exception without a reason won't be accepted.

## Dependencies

`deny.toml` sets the policy that `cargo deny check` enforces: no crates with known vulnerabilities, no direct dependencies that are unmaintained, only the licences on its allow list, no wildcard versions, and crates from crates.io only. A new licence or an advisory fails the check until someone looks at it. If an advisory can't be fixed with `cargo update -p <crate>`, add it to `ignore` with a reason. CI also runs weekly, so new advisories show up without a push. Dependabot opens weekly update pull requests for the crates, the web UI's packages and the actions, with minor and patch updates grouped. It holds back the major versions of Svelte, Vite, the Svelte Vite plugin and TypeScript; `.github/dependabot.yml` says why. The Rust version in the Dockerfile (`RUST_VERSION`) and `rust-toolchain.toml` is bumped by hand, the two together, and so are `CLAUDE_CODE_VERSION` in the Dockerfile, the nightly in `miri-toolchain`, whose comment says how to pick a date, and the cargo-deny release in `cargo-deny-release`: bump the version and both SHA-256s, then run `verify`, as its comment says.

## Releasing

The crate, the chart and the image share one version number.

1. Set the new version in `crates/feeling-rusty/Cargo.toml` and in both `version` and `appVersion` in `chart/Chart.yaml`, and run `cargo check` so `Cargo.lock` follows.
2. Run `scripts/check-versions.sh` (it's part of `scripts/check.sh`), then merge to `main`.
3. Tag the merge commit `vX.Y.Z` and push the tag.

The tag runs `.github/workflows/image.yml`. It fails if the tag doesn't match `Cargo.toml`, builds the image for amd64 and arm64, and pushes it to `ghcr.io/sixeyed/feeling-rusty` as `X.Y.Z`, `X.Y`, `latest` and `sha-<commit>`. Then, if the tag matches `chart/Chart.yaml` too, it packages the chart and pushes it to `oci://ghcr.io/sixeyed/charts/feeling-rusty` as version `X.Y.Z`. Every push to `main` publishes the image as `edge` and `sha-<commit>`, and nothing else.

## Challenges

To write or change a challenge, see [docs/authoring.md](docs/authoring.md).
