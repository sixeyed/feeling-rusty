#!/usr/bin/env bash
# Run what CI runs, before you push: the commands of the rust, challenges, deny,
# web and chart jobs in .github/workflows/ci.yml, one job after another in that
# order (CI runs the jobs in parallel), stopping at the first failure. CI doesn't
# call this script, so keep the two in step: a change to a command there belongs
# here too.
#
# Needs rustup, cargo-deny, Node with npm, and Helm. It installs the nightly
# pinned in miri-toolchain with Miri (about 600 MB), which the miri check's
# tests and verify run. cargo-deny it only looks for: the deny check's tests and
# verify run the release pinned in cargo-deny-release, so install that one
# (cargo install --locked cargo-deny@<version>, or on Linux
# scripts/install-cargo-deny.sh ~/.local/bin, which CI runs).
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n==> %s\n' "$*"; }

# rust
step "Install the Rust toolchain from rust-toolchain.toml"
rustup toolchain install
step "Install the nightly for Miri from miri-toolchain"
miri_toolchain=$(grep -m1 -v -E '^[[:space:]]*(#|$)' miri-toolchain | tr -d '[:space:]')
rustup toolchain install "$miri_toolchain" --profile minimal --component miri,rust-src
cargo "+$miri_toolchain" miri setup
step "Find cargo-deny, pinned in cargo-deny-release"
deny_version=$(grep -m1 -v -E '^[[:space:]]*(#|$)' cargo-deny-release | tr -d '[:space:]')
if ! installed=$(cargo deny --version 2>/dev/null); then
  echo "cargo-deny isn't installed, and the deny check's tests need it: cargo install --locked cargo-deny@$deny_version" >&2
  exit 1
fi
echo "$installed"
if [ "$installed" != "cargo-deny $deny_version" ]; then
  echo "note: cargo-deny-release pins $deny_version, which CI and the image run; reports may differ from $installed" >&2
fi
step "Formatting"
cargo fmt --check
step "Clippy"
cargo clippy --all-targets --locked -- -D warnings
step "Tests"
cargo test --locked

# challenges
step "Verify every challenge"
cargo run --locked -- --content content verify

# deny (what EmbarkStudios/cargo-deny-action runs by default)
step "Dependency policy"
cargo deny --all-features check

# web
step "Install the web UI's packages"
(cd web && npm ci)
step "Type check the web UI"
(cd web && npm run check)
step "Build the web UI"
(cd web && npm run build)
step "Check web/dist is current"
# git status also catches new files the build added.
test -z "$(git status --porcelain -- web/dist)" || {
  git status --short -- web/dist
  echo "web/dist is stale: run 'cd web && npm ci && npm run build' and commit web/dist" >&2
  exit 1
}

# chart
step "Lint the Helm chart"
helm lint chart --strict
step "Render the Helm chart"
helm template rusty chart > /dev/null
step "Check the chart version matches the crate"
scripts/check-versions.sh

printf '\nAll checks passed.\n'
