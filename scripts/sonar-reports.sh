#!/usr/bin/env bash
# sonar-reports.sh: produce the reports SonarQube Cloud imports, in target/sonar/:
#   - clippy-report.json  Clippy findings (`--message-format=json`)
#   - lcov.info           test coverage from cargo-llvm-cov (LCOV)
#
# CI runs this in a job without secrets or an OIDC token; a separate job
# uploads the reports to SonarQube Cloud without running any repo code
# (.github/workflows/ci.yml). Run it locally to inspect coverage the same way.
#
# Usage: scripts/sonar-reports.sh            (from any directory)
# Requires: the pinned toolchain plus the llvm-tools-preview component
# (`rustup component add llvm-tools-preview`), and cargo-llvm-cov at the
# version in scripts/tool-versions.env.

set -euo pipefail

cd "$(dirname "$0")/.."

out_dir="target/sonar"
mkdir -p "$out_dir"

echo "==> Clippy report ($out_dir/clippy-report.json)"
# Findings are data here, not failures: check.sh is the gate that fails on them.
cargo clippy --workspace --all-targets --all-features --locked \
  --message-format=json >"$out_dir/clippy-report.json"

echo "==> Coverage ($out_dir/lcov.info)"
cargo llvm-cov --workspace --all-features --locked \
  --lcov --output-path "$out_dir/lcov.info"
