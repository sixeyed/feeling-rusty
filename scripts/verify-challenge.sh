#!/usr/bin/env bash
# Verify one challenge directory. Usage: scripts/verify-challenge.sh content/<level>/<slug>
set -uo pipefail
dir="${1:?challenge dir}"; dir="$(cd "$dir" && pwd)"
fail() { echo "FAIL: $*"; exit 1; }
for f in challenge.toml brief.md hints.md walkthrough.md starter/Cargo.toml solution; do
  [ -e "$dir/$f" ] || fail "missing $f"
done
stages=$(grep -E '^id = "(core|stretch[0-9])"' "$dir/challenge.toml" | sed -E 's/id = "(.*)"/\1/')
[ -n "$stages" ] || fail "no stages in challenge.toml"
for s in $stages; do
  for f in brief.md hints.md walkthrough.md; do
    grep -q "<!-- stage: $s -->" "$dir/$f" || fail "$f has no marker for stage $s"
  done
  [ -f "$dir/starter/tests/$s.rs" ] || fail "missing starter/tests/$s.rs"
done
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}/feeling-rusty-verify-target}"
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
cp -R "$dir/starter/." "$work/"
( cd "$work" && cargo test --quiet --test core >/dev/null 2>&1 ) && fail "starter already passes the core stage"
cp -R "$dir/solution/." "$work/"
cd "$work"
for s in $stages; do
  cargo test --quiet --test "$s" >"$work/.out" 2>&1 || { cat "$work/.out"; fail "solution fails stage $s"; }
done
cargo clippy --quiet --all-targets -- -D warnings >"$work/.out" 2>&1 || { cat "$work/.out"; fail "clippy not clean"; }
cargo fmt --check >"$work/.out" 2>&1 || { cat "$work/.out"; fail "rustfmt not clean"; }
echo "OK: $(basename "$dir")"
