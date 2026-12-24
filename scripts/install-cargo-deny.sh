#!/usr/bin/env bash
# Install the cargo-deny release pinned in cargo-deny-release into a folder:
# its prebuilt, statically linked Linux binary from the release on GitHub,
# checked against the SHA-256 pinned beside the version. The Dockerfile and CI
# run it; on a Mac, `cargo install --locked cargo-deny@<version>` does the same
# job.
#
#   scripts/install-cargo-deny.sh <folder> [<path to cargo-deny-release>]
set -euo pipefail

dest=${1:?usage: install-cargo-deny.sh <folder> [<path to cargo-deny-release>]}
pin=${2:-"$(dirname "$0")/../cargo-deny-release"}

version=$(grep -m1 -v -E '^[[:space:]]*(#|$)' "$pin" | tr -d '[:space:]')
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64 | Linux-amd64) target=x86_64-unknown-linux-musl ;;
  Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-musl ;;
  *)
    echo "No prebuilt cargo-deny for $(uname -s) $(uname -m) here: cargo install --locked cargo-deny@$version" >&2
    exit 1
    ;;
esac
sum=$(awk -v t="$target" '$1 == t { print $2 }' "$pin")
if [ -z "$sum" ]; then
  echo "$pin has no SHA-256 for $target" >&2
  exit 1
fi

name="cargo-deny-$version-$target"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
curl -fsSL --retry 3 -o "$work/$name.tar.gz" \
  "https://github.com/EmbarkStudios/cargo-deny/releases/download/$version/$name.tar.gz"
echo "$sum  $work/$name.tar.gz" | sha256sum -c --quiet -
tar -xzf "$work/$name.tar.gz" -C "$work" "$name/cargo-deny"
mkdir -p "$dest"
install -m 0755 "$work/$name/cargo-deny" "$dest/cargo-deny"
"$dest/cargo-deny" --version
