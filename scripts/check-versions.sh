#!/usr/bin/env bash
# The crate, the chart and the image a chart installs share one version number.
# Fail if chart/Chart.yaml has drifted from crates/feeling-rusty/Cargo.toml.
set -euo pipefail
cd "$(dirname "$0")/.."

crate=$(grep -m1 '^version' crates/feeling-rusty/Cargo.toml | cut -d'"' -f2)
chart=$(grep -m1 '^version:' chart/Chart.yaml | awk '{print $2}')
app=$(grep -m1 '^appVersion:' chart/Chart.yaml | awk '{print $2}' | tr -d '"')

if [ "$chart" != "$crate" ] || [ "$app" != "$crate" ]; then
  echo "version mismatch: crate $crate, chart version $chart, chart appVersion $app" >&2
  exit 1
fi
echo "crate, chart and appVersion are all $crate"
